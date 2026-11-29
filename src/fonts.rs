use std::cell::Cell;

use slint::fontique_012::{fontique, set_shared_collection};

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "linux")]
mod linux;

thread_local! {
    static CONFIGURED: Cell<bool> = const { Cell::new(false) };
}

const HANI_SC_PREFERENCES: &[&str] = &[
    "Microsoft YaHei UI",
    "Microsoft YaHei",
    "PingFang SC",
    "Noto Sans CJK SC",
    "Noto Sans SC",
    "Source Han Sans SC",
    "Source Han Sans CN",
    "HarmonyOS Sans SC",
    "MiSans",
    "Sarasa Gothic SC",
    "WenQuanYi Micro Hei",
    "WenQuanYi Zen Hei",
    "Hiragino Sans GB",
    "SimHei",
    "Droid Sans Fallback",
];

const HANI_TC_PREFERENCES: &[&str] = &[
    "Microsoft JhengHei UI",
    "Microsoft JhengHei",
    "PingFang TC",
    "Noto Sans CJK TC",
    "Noto Sans TC",
    "Source Han Sans TC",
    "Source Han Sans TW",
    "Noto Sans CJK HK",
    "WenQuanYi Micro Hei",
];

const JP_PREFERENCES: &[&str] = &[
    "Hiragino Sans",
    "Yu Gothic UI",
    "Yu Gothic",
    "Meiryo",
    "Noto Sans CJK JP",
    "Noto Sans JP",
    "Source Han Sans JP",
];

const KR_PREFERENCES: &[&str] = &[
    "Apple SD Gothic Neo",
    "Malgun Gothic",
    "Noto Sans CJK KR",
    "Noto Sans KR",
    "Source Han Sans KR",
];

fn resolve_preferred_ids(
    collection: &mut fontique::Collection,
    preferences: &[&str],
) -> Vec<fontique::FamilyId> {
    let mut ids = Vec::new();
    for name in preferences {
        if let Some(family) = collection.family_by_name(name) {
            let id = family.id();
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
    }
    // Fallback heuristic for distros/devices with differently cased or regional CJK family names.
    if ids.is_empty() {
        let candidates: Vec<String> = collection
            .family_names()
            .filter(|name| {
                let lower = name.to_ascii_lowercase();
                lower.contains("cjk")
                    || lower.contains("han sans")
                    || lower.contains("yahei")
                    || lower.contains("pingfang")
                    || lower.contains("wenquanyi")
                    || lower.contains("noto sans sc")
                    || lower.contains("noto sans tc")
                    || lower.contains("droid sans fallback")
            })
            .map(str::to_owned)
            .collect();
        for name in candidates {
            if let Some(family) = collection.family_by_name(&name) {
                let id = family.id();
                if !ids.contains(&id) {
                    ids.push(id);
                }
            }
        }
    }
    ids
}

fn apply_script_fallbacks(
    collection: &mut fontique::Collection,
    script: [u8; 4],
    locales: &[Option<&str>],
    preferred: &[fontique::FamilyId],
    system_first: Option<fontique::FamilyId>,
) {
    if preferred.is_empty() && system_first.is_none() {
        return;
    }
    let script = fontique::Script::from_bytes(script);
    for locale in locales {
        let parsed = locale.and_then(|tag| fontique::Language::parse(tag).ok());
        let key = fontique::FallbackKey::new(script, parsed.as_ref());
        let merged = unique(
            system_first
                .into_iter()
                .chain(preferred.iter().copied())
                .chain(collection.fallback_families(key)),
        );
        collection.set_fallbacks(key, merged.into_iter());
    }
}

fn unique(ids: impl IntoIterator<Item = fontique::FamilyId>) -> Vec<fontique::FamilyId> {
    let mut result = Vec::new();
    for id in ids {
        if !result.contains(&id) {
            result.push(id);
        }
    }
    result
}

fn set_default_families(collection: &mut fontique::Collection, preferred: &[fontique::FamilyId]) {
    if preferred.is_empty() {
        return;
    }
    // Slint tries SystemUi before SansSerif. Fontique keeps the built-in
    // families after these overrides. Keep CJK additions in script fallback
    // so a generic Simplified Chinese face doesn't preempt other locales.
    for generic in [
        fontique::GenericFamily::SystemUi,
        fontique::GenericFamily::SansSerif,
    ] {
        collection.set_generic_families(generic, preferred.iter().copied());
    }
}

/// Follow the system UI font and supplement the system's missing-glyph fallback.
///
/// Call on the Slint UI thread before initializing its platform or constructing
/// any components. Repeated calls on that thread do nothing. On Android 10+
/// uses the native system font matcher. On Linux, reads supported desktop
/// settings and falls back to Fontconfig.
///
/// An installed family in `TEMPO_UI_FONT_FAMILY` or a readable font file in
/// `SLINT_DEFAULT_FONT` can override automatic detection.
pub fn configure_system_fonts() -> Result<(), slint::PlatformError> {
    if CONFIGURED.get() {
        return Ok(());
    }
    let mut collection = fontique::Collection::new(fontique::CollectionOptions {
        shared: true,
        ..Default::default()
    });

    let sc = resolve_preferred_ids(&mut collection, HANI_SC_PREFERENCES);
    let tc = resolve_preferred_ids(&mut collection, HANI_TC_PREFERENCES);
    let jp = resolve_preferred_ids(&mut collection, JP_PREFERENCES);
    let kr = resolve_preferred_ids(&mut collection, KR_PREFERENCES);

    let system = SystemFonts::detect(&mut collection);

    let file_override = std::env::var_os("SLINT_DEFAULT_FONT")
        .and_then(|path| std::fs::read(path).ok())
        .map(|bytes| collection.register_fonts(bytes.into(), None))
        .unwrap_or_default();
    let family_override = std::env::var("TEMPO_UI_FONT_FAMILY")
        .ok()
        .and_then(|name| collection.family_by_name(name.trim()))
        .map(|family| family.id());
    let primary = unique(
        family_override
            .into_iter()
            .chain(file_override.into_iter().map(|(id, _)| id))
            .chain(system.primary),
    );

    // Register both locale-less and locale-qualified keys so Slint/parley
    // resolves Simplified/Traditional Chinese, Japanese, and Korean reliably.
    apply_script_fallbacks(
        &mut collection,
        *b"Hani",
        &[
            None,
            Some("zh"),
            Some("zh-Hans"),
            Some("zh-CN"),
            Some("zh-SG"),
        ],
        &sc,
        system.sc,
    );
    apply_script_fallbacks(
        &mut collection,
        *b"Hani",
        &[Some("zh-Hant"), Some("zh-TW"), Some("zh-HK"), Some("zh-MO")],
        if tc.is_empty() { &sc } else { &tc },
        system.tc,
    );
    apply_script_fallbacks(
        &mut collection,
        *b"Hani",
        &[Some("ja"), Some("ja-JP")],
        &jp,
        system.ja_han,
    );
    apply_script_fallbacks(
        &mut collection,
        *b"Hani",
        &[Some("ko"), Some("ko-KR")],
        &kr,
        system.ko_han,
    );
    apply_script_fallbacks(
        &mut collection,
        *b"Hira",
        &[None, Some("ja"), Some("ja-JP")],
        &jp,
        system.hira,
    );
    apply_script_fallbacks(
        &mut collection,
        *b"Kana",
        &[None, Some("ja"), Some("ja-JP")],
        &jp,
        system.kana,
    );
    apply_script_fallbacks(
        &mut collection,
        *b"Hang",
        &[None, Some("ko"), Some("ko-KR")],
        &kr,
        system.hang,
    );

    set_default_families(&mut collection, &primary);

    let result = set_shared_collection(collection);
    if result.is_ok() {
        CONFIGURED.set(true);
    }
    result
}

#[derive(Default)]
struct SystemFonts {
    primary: Option<fontique::FamilyId>,
    sc: Option<fontique::FamilyId>,
    tc: Option<fontique::FamilyId>,
    ja_han: Option<fontique::FamilyId>,
    ko_han: Option<fontique::FamilyId>,
    hira: Option<fontique::FamilyId>,
    kana: Option<fontique::FamilyId>,
    hang: Option<fontique::FamilyId>,
}

impl SystemFonts {
    fn detect(_collection: &mut fontique::Collection) -> Self {
        #[cfg(target_os = "android")]
        return android::detect(_collection);

        #[cfg(target_os = "linux")]
        return Self {
            primary: linux::preferred_family(_collection),
            ..Self::default()
        };

        #[cfg(not(any(target_os = "android", target_os = "linux")))]
        Self::default()
    }
}

/// Compatibility entry point. Also follows the system UI font.
pub fn configure_cjk_fallbacks() -> Result<(), slint::PlatformError> {
    configure_system_fonts()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configure_cjk_fallbacks_is_idempotent() {
        let first = configure_cjk_fallbacks();
        let second = configure_system_fonts();
        assert!(first.is_ok());
        assert!(second.is_ok());
    }

    #[test]
    fn system_face_precedes_extra_script_fallbacks() {
        use fontique::{FamilyId, GenericFamily};
        let mut collection = fontique::Collection::new(fontique::CollectionOptions {
            system_fonts: false,
            ..Default::default()
        });
        let [custom, system, fallback] = std::array::from_fn(|_| FamilyId::new());
        set_default_families(&mut collection, &[custom]);
        apply_script_fallbacks(
            &mut collection,
            *b"Hani",
            &[None],
            &[fallback, system],
            Some(system),
        );
        assert_eq!(
            collection.generic_families(GenericFamily::SystemUi).next(),
            Some(custom)
        );
        assert_eq!(
            collection.generic_families(GenericFamily::SansSerif).next(),
            Some(custom)
        );
        let han = fontique::Script::from_bytes(*b"Hani");
        assert_eq!(
            collection.fallback_families(han).collect::<Vec<_>>(),
            [system, fallback]
        );
    }
}

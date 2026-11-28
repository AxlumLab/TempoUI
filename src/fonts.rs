use std::sync::OnceLock;

use slint::fontique_012::{fontique, set_shared_collection};

static CONFIGURED: OnceLock<()> = OnceLock::new();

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
) {
    if preferred.is_empty() {
        return;
    }
    let script = fontique::Script::from_bytes(script);
    for locale in locales {
        let parsed = locale.and_then(|tag| fontique::Language::parse(tag).ok());
        let key = fontique::FallbackKey::new(script, parsed.as_ref());
        let mut merged = preferred.to_vec();
        let existing: Vec<_> = collection.fallback_families(key).collect();
        for id in existing {
            if !merged.contains(&id) {
                merged.push(id);
            }
        }
        collection.set_fallbacks(key, merged.into_iter());
    }
}

/// Configure reliable cross-platform CJK font fallbacks for Slint/fontique
/// across Linux, Windows, macOS, and Android without bundling font files.
///
/// Safe to call more than once; call before constructing a Slint window.
pub fn configure_cjk_fallbacks() -> Result<(), slint::PlatformError> {
    if CONFIGURED.get().is_some() {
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
    );
    apply_script_fallbacks(
        &mut collection,
        *b"Hani",
        &[Some("zh-Hant"), Some("zh-TW"), Some("zh-HK"), Some("zh-MO")],
        if tc.is_empty() { &sc } else { &tc },
    );
    apply_script_fallbacks(
        &mut collection,
        *b"Hira",
        &[None, Some("ja"), Some("ja-JP")],
        &jp,
    );
    apply_script_fallbacks(
        &mut collection,
        *b"Kana",
        &[None, Some("ja"), Some("ja-JP")],
        &jp,
    );
    apply_script_fallbacks(
        &mut collection,
        *b"Hang",
        &[None, Some("ko"), Some("ko-KR")],
        &kr,
    );

    // Append CJK families to GenericFamily::SansSerif so mixed Latin + CJK runs
    // always have an explicit CJK fallback in the default sans-serif chain.
    if !sc.is_empty() {
        collection.append_generic_families(fontique::GenericFamily::SansSerif, sc.into_iter());
    }

    let result = set_shared_collection(collection);
    if result.is_ok() {
        let _ = CONFIGURED.set(());
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configure_cjk_fallbacks_is_idempotent() {
        let first = configure_cjk_fallbacks();
        let second = configure_cjk_fallbacks();
        assert!(first.is_ok());
        assert!(second.is_ok());
    }
}

// AFontMatcher is available from API 29. Resolve it at runtime so the same
// library can still load on older Android releases.
use std::{
    collections::HashMap,
    ffi::{CStr, OsStr, c_char, c_void},
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    ptr,
};

use libloading::{Library, Symbol};

use super::{SystemFonts, fontique};

type Handle = *mut c_void;
type FontKey = (PathBuf, u32);

pub(super) fn detect(collection: &mut fontique::Collection) -> SystemFonts {
    let samples = native_fonts().unwrap_or_default();
    let [native_ui, sc, tc, ja_han, ko_han, hira, kana, hang] = samples;
    let root =
        std::env::var_os("ANDROID_ROOT").map_or_else(|| PathBuf::from("/system"), PathBuf::from);
    let configured = configured_ui_font(&root);

    let mut known = HashMap::new();
    for id in collection.family_ids().collect::<Vec<_>>() {
        if let Some(family) = collection.family(id) {
            for font in family.fonts() {
                if let fontique::SourceKind::Path(path) = &font.source().kind {
                    known.insert(((**path).to_owned(), font.index()), id);
                }
            }
        }
    }

    let mut resolve = |key: FontKey| {
        if let Some(id) = known.get(&key) {
            return Some(*id);
        }
        // OEM or updated fonts can live outside Fontique's /system/fonts scan.
        // One TTC can contain several different language variants.
        let bytes = std::fs::read(&key.0).ok()?;
        for (id, fonts) in collection.register_fonts(bytes.into(), None) {
            for font in fonts {
                known.insert((key.0.clone(), font.index()), id);
            }
        }
        known.get(&key).copied()
    };

    // Some ROMs swap the configured face through a symlink, but still return
    // the stock face from AFontMatcher. Respect that explicit redirect unless
    // the native matcher already identifies a font outside the system scan.
    let redirected = configured.as_ref().filter(|(path, _)| {
        path.is_symlink()
            && native_ui
                .as_ref()
                .is_none_or(|(native, _)| native.starts_with(root.join("fonts")))
    });
    let primary = redirected
        .cloned()
        .into_iter()
        .chain(native_ui)
        .chain(configured)
        .find_map(&mut resolve);
    let [sc, tc, ja_han, ko_han, hira, kana, hang] =
        [sc, tc, ja_han, ko_han, hira, kana, hang].map(|key| key.and_then(&mut resolve));
    SystemFonts {
        primary,
        sc,
        tc,
        ja_han,
        ko_han,
        hira,
        kana,
        hang,
    }
}

fn configured_ui_font(root: &Path) -> Option<FontKey> {
    // Legacy Android/OEM configuration is best-effort. On systems that don't
    // expose it, use the native matcher or Fontique's built-in discovery.
    let xml = std::fs::read_to_string(root.join("etc/fonts.xml")).ok()?;
    let (file, index) = configured_ui_face(&xml)?;
    Some((root.join("fonts").join(file), index))
}

fn configured_ui_face(xml: &str) -> Option<(String, u32)> {
    let document = roxmltree::Document::parse(xml).ok()?;
    let root = document.root_element();
    if !root.has_tag_name("familyset") {
        return None;
    }
    let families = || root.children().filter(|node| node.has_tag_name("family"));
    let family = families()
        .find(|node| node.attribute("name") == Some("sans-serif"))
        .or_else(|| {
            let alias = root.children().find(|node| {
                node.has_tag_name("alias")
                    && node.attribute("name") == Some("sans-serif")
                    && node.attribute("weight").is_none()
            })?;
            let target = alias.attribute("to")?;
            families().find(|node| node.attribute("name") == Some(target))
        })?;
    let regular = family
        .children()
        .filter(|node| {
            node.has_tag_name("font")
                && match node.attribute("style") {
                    None | Some("normal") => true,
                    _ => false,
                }
        })
        .filter(|node| node.attribute("fallbackFor").is_none())
        .min_by_key(|node| {
            node.attribute("weight")
                .and_then(|weight| weight.parse::<u16>().ok())
                .unwrap_or(400)
                .abs_diff(400)
        })?;
    let file = regular.text()?.trim();
    let index = regular.attribute("index").unwrap_or("0").parse().ok()?;
    (!file.is_empty()).then(|| (file.to_owned(), index))
}

fn native_fonts() -> Option<[Option<FontKey>; 8]> {
    // Android initializes the native matcher in app processes. It can crash
    // in a standalone shell executable, where Minikin has no font collection.
    unsafe extern "C" {
        fn getuid() -> u32;
    }
    if unsafe { getuid() } % 100_000 < 10_000 {
        return None;
    }
    // SAFETY: libandroid.so is a public platform library. The function
    // signatures below match <android/font_matcher.h> and <android/font.h>.
    unsafe { detect_native() }
}

unsafe fn detect_native() -> Option<[Option<FontKey>; 8]> {
    // Resolve every entry point before allocating any NDK handles.
    let library = unsafe { Library::new("libandroid.so") }.ok()?;
    let create: Symbol<unsafe extern "C" fn() -> Handle> =
        unsafe { library.get(b"AFontMatcher_create") }.ok()?;
    let destroy: Symbol<unsafe extern "C" fn(Handle)> =
        unsafe { library.get(b"AFontMatcher_destroy") }.ok()?;
    let locales: Symbol<unsafe extern "C" fn(Handle, *const c_char)> =
        unsafe { library.get(b"AFontMatcher_setLocales") }.ok()?;
    let find: Symbol<
        unsafe extern "C" fn(Handle, *const c_char, *const u16, u32, *mut u32) -> Handle,
    > = unsafe { library.get(b"AFontMatcher_match") }.ok()?;
    let file: Symbol<unsafe extern "C" fn(Handle) -> *const c_char> =
        unsafe { library.get(b"AFont_getFontFilePath") }.ok()?;
    let index: Symbol<unsafe extern "C" fn(Handle) -> usize> =
        unsafe { library.get(b"AFont_getCollectionIndex") }.ok()?;
    let close: Symbol<unsafe extern "C" fn(Handle)> =
        unsafe { library.get(b"AFont_close") }.ok()?;

    let matcher = unsafe { create() };
    if matcher.is_null() {
        return None;
    }
    let probe = |character: char, locale: &CStr| -> Option<FontKey> {
        let mut units = [0; 2];
        let text = character.encode_utf16(&mut units);
        // SAFETY: the matcher is live, the strings are NUL-terminated and the
        // UTF-16 slice has the declared length. Copy the path before closing.
        unsafe {
            locales(matcher, locale.as_ptr());
            let font = find(
                matcher,
                c"sans-serif".as_ptr(),
                text.as_ptr(),
                text.len() as u32,
                ptr::null_mut(),
            );
            if font.is_null() {
                return None;
            }
            let path = file(font);
            let key = (!path.is_null()).then(|| {
                let path = OsStr::from_bytes(CStr::from_ptr(path).to_bytes());
                (PathBuf::from(path), index(font) as u32)
            });
            close(font);
            key
        }
    };

    let samples = [
        probe('A', c""),
        probe('骨', c"zh-CN"),
        probe('骨', c"zh-TW"),
        probe('骨', c"ja-JP"),
        probe('骨', c"ko-KR"),
        probe('あ', c"ja-JP"),
        probe('ア', c"ja-JP"),
        probe('한', c"ko-KR"),
    ];
    unsafe { destroy(matcher) };

    Some(samples)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configured_sans_serif_uses_normal_regular_face_and_ttc_index() {
        let xml = r#"<familyset version="23">
            <alias name="sans-serif" to="vendor-ui"/>
            <family name="vendor-ui">
                <font weight="400" style="italic">Italic.ttf</font>
                <font weight="700" style="normal">Bold.ttf</font>
                <font weight="400" style="normal" index="2"> Vendor.ttc
                    <axis tag="wght" stylevalue="400"/>
                </font>
            </family>
        </familyset>"#;
        assert_eq!(configured_ui_face(xml), Some(("Vendor.ttc".into(), 2)));
        assert_eq!(configured_ui_face("<invalid/>"), None);
    }
}

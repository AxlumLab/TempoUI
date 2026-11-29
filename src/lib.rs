//! Slint components and Rust host helpers for Tempo UI.

#[cfg(feature = "cjk-font-fallback")]
pub mod fonts;
pub mod navigation;

/// Returns the bundled Slint library entry point.
///
/// Add Tempo UI to the application's build dependencies and register this path
/// under `tempo-ui` with Slint's compiler configuration to import `@tempo-ui`.
pub fn slint_library_path() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui/index.slint")
}

#[cfg(test)]
mod tests {
    #[test]
    fn slint_library_entry_is_available() {
        assert!(super::slint_library_path().is_file());
    }
}

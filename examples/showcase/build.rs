use std::collections::HashMap;

fn main() {
    let libraries = HashMap::from([("tempo-ui".into(), tempo_ui::slint_library_path())]);

    let config = slint_build::CompilerConfiguration::new()
        .with_library_paths(libraries)
        .embed_resources(slint_build::EmbedResourcesKind::EmbedFiles);
    slint_build::compile_with_config("ui/catalog.slint", config)
        .expect("compile Tempo UI showcase");
}

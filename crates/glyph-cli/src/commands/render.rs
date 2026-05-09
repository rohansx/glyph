use anyhow::{Context, Result};
use std::path::PathBuf;

pub fn run(input: PathBuf, output: Option<PathBuf>) -> Result<()> {
    let src = std::fs::read_to_string(&input)
        .with_context(|| format!("reading {}", input.display()))?;
    let stem = input
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    let yaml_path = input.with_file_name(format!("{}.glyph.yaml", stem));
    let yaml = if yaml_path.exists() {
        Some(
            std::fs::read_to_string(&yaml_path)
                .with_context(|| format!("reading {}", yaml_path.display()))?,
        )
    } else {
        None
    };
    let html = glyph_render::render_with_sidecar(&src, yaml.as_deref())?;
    let out_path = output.unwrap_or_else(|| input.with_extension("html"));
    std::fs::write(&out_path, html)
        .with_context(|| format!("writing {}", out_path.display()))?;
    println!("rendered → {}", out_path.display());
    Ok(())
}

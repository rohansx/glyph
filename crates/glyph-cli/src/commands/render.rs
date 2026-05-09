use anyhow::{Context, Result};
use std::path::PathBuf;

pub fn run(input: PathBuf, output: Option<PathBuf>) -> Result<()> {
    let src = std::fs::read_to_string(&input)
        .with_context(|| format!("reading {}", input.display()))?;
    let html = glyph_render::render_markdown_only(&src)?;
    let out_path = output.unwrap_or_else(|| input.with_extension("html"));
    std::fs::write(&out_path, html)
        .with_context(|| format!("writing {}", out_path.display()))?;
    println!("rendered → {}", out_path.display());
    Ok(())
}

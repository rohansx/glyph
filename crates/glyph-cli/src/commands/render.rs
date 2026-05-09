use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub fn run(input: PathBuf, output: Option<PathBuf>) -> Result<()> {
    if input.is_dir() {
        if output.is_some() {
            anyhow::bail!("--output is not supported for directory inputs");
        }
        let mut count = 0;
        for entry in WalkDir::new(&input).into_iter().filter_map(|e| e.ok()) {
            let p = entry.path();
            if p.extension().and_then(|s| s.to_str()) == Some("md") {
                render_file(p, None)?;
                count += 1;
            }
        }
        println!("rendered {} file(s)", count);
        return Ok(());
    }
    render_file(&input, output)
}

fn render_file(input: &Path, output: Option<PathBuf>) -> Result<()> {
    let src = fs::read_to_string(input).with_context(|| format!("reading {}", input.display()))?;
    let stem = input
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    let yaml_path = input.with_file_name(format!("{}.glyph.yaml", stem));
    let yaml = if yaml_path.exists() {
        Some(fs::read_to_string(&yaml_path)?)
    } else {
        None
    };
    let html = glyph_render::render_with_sidecar(&src, yaml.as_deref())?;
    let out_path = output.unwrap_or_else(|| input.with_extension("html"));
    fs::write(&out_path, html).with_context(|| format!("writing {}", out_path.display()))?;
    println!("rendered → {}", out_path.display());
    Ok(())
}

use anyhow::Result;
use std::fs;
use std::path::Path;

const DEFAULT_GLYPH_TOML: &str = include_str!("../assets/default-glyph.toml");

pub fn run() -> Result<()> {
    let cwd = std::env::current_dir()?;
    ensure_dir(&cwd.join(".glyph/themes"))?;
    ensure_dir(&cwd.join(".glyph/components"))?;
    ensure_dir(&cwd.join(".claude/skills/glyph"))?;
    write_if_missing(&cwd.join("glyph.toml"), DEFAULT_GLYPH_TOML)?;
    write_if_missing(
        &cwd.join(".claude/skills/glyph/SKILL.md"),
        glyph_skill::SKILL_MD,
    )?;
    println!("✔ glyph initialized in {}", cwd.display());
    Ok(())
}

fn ensure_dir(p: &Path) -> Result<()> {
    if !p.exists() {
        fs::create_dir_all(p)?;
    }
    Ok(())
}

fn write_if_missing(p: &Path, content: &str) -> Result<()> {
    if p.exists() {
        println!("  skipped (exists): {}", p.display());
        return Ok(());
    }
    fs::write(p, content)?;
    println!("  created: {}", p.display());
    Ok(())
}

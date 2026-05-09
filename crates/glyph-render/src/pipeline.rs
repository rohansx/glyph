use crate::assembly::{assemble_with_toc, build_toc, render_body_with_visuals};
use anyhow::{Context, Result};
use glyph_core::{parse_markdown, sidecar::load_sidecar};
use markdown::{to_mdast, ParseOptions};

const DEFAULT_CSS: &str = include_str!("assets/default.css");

pub fn render_markdown_only(src: &str) -> Result<String> {
    render_with_sidecar(src, None)
}

pub fn render_with_sidecar(src: &str, yaml: Option<&str>) -> Result<String> {
    // resolve visuals to fail loudly on missing names
    let doc = parse_markdown(src)?;
    let sidecar = if let Some(y) = yaml {
        Some(load_sidecar(y).context("loading sidecar")?)
    } else {
        None
    };
    let refs = doc.find_visual_refs();
    if let Some(sc) = &sidecar {
        for name in &refs {
            if !sc.visuals.contains_key(name) {
                anyhow::bail!(
                    "unresolved visual: '{}' is referenced in markdown but not defined in the sidecar",
                    name
                );
            }
        }
    } else if !refs.is_empty() {
        anyhow::bail!(
            "unresolved visual: '{}' referenced but no sidecar provided",
            refs[0]
        );
    }

    // build toc + render body
    let mut opts = ParseOptions::gfm();
    opts.constructs.frontmatter = true;
    let root = to_mdast(src, &opts).map_err(|e| anyhow::anyhow!("{}", e))?;
    let toc = build_toc(&root).unwrap_or_default();
    let body = render_body_with_visuals(src, sidecar.as_ref())?;
    Ok(assemble_with_toc("glyph", &toc, &body, DEFAULT_CSS))
}

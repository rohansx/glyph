use crate::assembly::{assemble_with_toc, build_toc, render_body};
use anyhow::Result;
use markdown::{to_mdast, ParseOptions};

const DEFAULT_CSS: &str = include_str!("assets/default.css");

pub fn render_markdown_only(src: &str) -> Result<String> {
    let mut opts = ParseOptions::gfm();
    opts.constructs.frontmatter = true;
    let root = to_mdast(src, &opts).map_err(|e| anyhow::anyhow!("{}", e))?;
    let toc = build_toc(&root).unwrap_or_default();
    let body = render_body(src)?;
    Ok(assemble_with_toc("glyph", &toc, &body, DEFAULT_CSS))
}

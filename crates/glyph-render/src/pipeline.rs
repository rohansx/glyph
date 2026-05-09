use crate::assembly::{assemble_html, render_body};
use anyhow::Result;

const DEFAULT_CSS: &str = include_str!("assets/default.css");

pub fn render_markdown_only(src: &str) -> Result<String> {
    let body = render_body(src)?;
    Ok(assemble_html("glyph", &body, DEFAULT_CSS))
}

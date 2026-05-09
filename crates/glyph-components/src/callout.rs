use crate::Component;
use anyhow::Result;
use glyph_core::Visual;

pub struct Callout;
impl Component for Callout {
    fn render(&self, _name: &str, _visual: &Visual) -> Result<String> {
        Ok(String::new())
    }
}

use crate::Component;
use anyhow::Result;
use glyph_core::Visual;

pub struct Diagram;
impl Component for Diagram {
    fn render(&self, _name: &str, _visual: &Visual) -> Result<String> {
        Ok(String::new())
    }
}

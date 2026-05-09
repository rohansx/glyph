use crate::Component;
use anyhow::Result;
use glyph_core::Visual;

pub struct Grid;
impl Component for Grid {
    fn render(&self, _name: &str, _visual: &Visual) -> Result<String> {
        Ok(String::new())
    }
}

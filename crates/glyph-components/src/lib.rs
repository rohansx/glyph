use anyhow::Result;
use glyph_core::Visual;

pub trait Component {
    fn render(&self, name: &str, visual: &Visual) -> Result<String>;
}

pub mod grid;
pub mod callout;
pub mod diagram;

pub fn render_visual(name: &str, visual: &Visual) -> Result<String> {
    match visual {
        Visual::Grid(_) => grid::Grid.render(name, visual),
        Visual::Diagram(_) => diagram::Diagram.render(name, visual),
        Visual::Diff(_) => Err(anyhow::anyhow!("diff visual is v0.2 scope")),
        Visual::Data(_) => Err(anyhow::anyhow!("data visual is v0.2 scope")),
        Visual::Island(_) => Err(anyhow::anyhow!("island visual is v0.2 scope")),
    }
}

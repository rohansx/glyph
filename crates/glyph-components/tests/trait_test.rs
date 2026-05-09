use glyph_components::render_visual;
use glyph_core::{Card, Grid, Visual};

#[test]
fn render_visual_compiles_for_grid_stub() {
    let v = Visual::Grid(Grid {
        cols: 3,
        cards: vec![Card {
            title: "a".into(),
            badge: None,
            body: "x".into(),
        }],
    });
    let html = render_visual("test", &v).unwrap();
    assert!(html.contains("visual-grid"));
    assert!(html.contains("data-visual=\"test\""));
}

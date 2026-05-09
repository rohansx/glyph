use glyph_components::render_visual;
use glyph_core::{Card, Grid, Visual};

#[test]
fn renders_grid_with_3_cards() {
    let v = Visual::Grid(Grid {
        cols: 3,
        cards: vec![
            Card {
                title: "a".into(),
                badge: None,
                body: "alpha".into(),
            },
            Card {
                title: "b".into(),
                badge: Some("selected".into()),
                body: "beta".into(),
            },
            Card {
                title: "c".into(),
                badge: Some("rejected".into()),
                body: "gamma".into(),
            },
        ],
    });
    let html = render_visual("cmp", &v).unwrap();
    assert!(html.contains("visual-grid"), "got: {}", html);
    assert!(html.contains("data-visual=\"cmp\""));
    assert!(html.contains("alpha"));
    assert!(html.contains("selected"));
    assert!(html.contains("--cols"));
}

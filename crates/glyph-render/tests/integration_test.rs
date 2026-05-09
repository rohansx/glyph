use glyph_render::render_with_sidecar;

#[test]
fn renders_grid_visual_inline() {
    let md = "# x\n\nintro\n\n> [!visual] cmp\n";
    let yaml = r#"
visuals:
  cmp:
    type: grid
    cols: 2
    cards:
      - title: a
        body: alpha
      - title: b
        badge: selected
        body: beta
"#;
    let html = render_with_sidecar(md, Some(yaml)).unwrap();
    assert!(html.contains("visual-grid"), "got: {}", html);
    assert!(html.contains("alpha"));
    assert!(html.contains("intro"));
}

#[test]
fn renders_without_sidecar() {
    let html = glyph_render::render_with_sidecar("# x", None).unwrap();
    assert!(html.contains("<h1") && html.contains("x"));
}

#[test]
fn fails_loudly_on_unresolved_visual() {
    let md = "# x\n\n> [!visual] missing\n";
    let yaml = "visuals: {}\n";
    let err = glyph_render::render_with_sidecar(md, Some(yaml)).unwrap_err();
    let msg = format!("{}", err);
    assert!(
        msg.to_lowercase().contains("unresolved") || msg.contains("missing"),
        "expected unresolved error; got: {}",
        msg
    );
}

use glyph_render::render_with_sidecar;

#[test]
fn renders_note_callout() {
    let html = render_with_sidecar("> [!note]\n> heads up", None).unwrap();
    assert!(
        html.contains("class=\"callout callout-note\""),
        "got: {}",
        html
    );
    assert!(html.contains("heads up"));
    assert!(html.contains("NOTE"));
}

#[test]
fn renders_risk_callout() {
    let html = render_with_sidecar("> [!risk]\n> watch out", None).unwrap();
    assert!(html.contains("callout-risk"));
    assert!(html.contains("watch out"));
}

#[test]
fn renders_warning_callout() {
    let html = render_with_sidecar("> [!warning]\n> careful", None).unwrap();
    assert!(html.contains("callout-warning"));
}

#[test]
fn renders_tip_callout() {
    let html = render_with_sidecar("> [!tip]\n> useful", None).unwrap();
    assert!(html.contains("callout-tip"));
}

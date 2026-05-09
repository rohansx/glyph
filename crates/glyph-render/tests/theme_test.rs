use glyph_render::render_markdown_only;

#[test]
fn includes_print_media_query() {
    let html = render_markdown_only("hi").unwrap();
    assert!(html.contains("@media print"));
}

#[test]
fn defines_callout_classes() {
    let html = render_markdown_only("hi").unwrap();
    assert!(html.contains(".callout-note"));
    assert!(html.contains(".callout-warning"));
    assert!(html.contains(".callout-risk"));
}

#[test]
fn responsive_max_width() {
    let html = render_markdown_only("hi").unwrap();
    assert!(html.contains("@media (max-width:"));
}

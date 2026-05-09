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

#[test]
fn doc_layout_includes_toc_for_multiple_h2_headings() {
    let src = "# title\n\n## section a\n\nbody a\n\n## section b\n\nbody b\n";
    let html = glyph_render::render_markdown_only(src).unwrap();
    assert!(
        html.contains("class=\"toc\""),
        "expected TOC; got: {}",
        html
    );
    assert!(html.contains("section a"));
    assert!(html.contains("section b"));
}

#[test]
fn no_toc_when_only_one_h2() {
    let src = "# title\n\n## only one section\n\nbody";
    let html = glyph_render::render_markdown_only(src).unwrap();
    assert!(
        !html.contains("class=\"toc\""),
        "expected no TOC; got: {}",
        html
    );
}

#[test]
fn headings_get_id_attributes() {
    let src = "# big title\n\n## section a";
    let html = glyph_render::render_markdown_only(src).unwrap();
    assert!(html.contains("id=\"big-title\""));
    assert!(html.contains("id=\"section-a\""));
}

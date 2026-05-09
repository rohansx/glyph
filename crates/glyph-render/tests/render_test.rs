use glyph_render::render_markdown_only;

#[test]
fn renders_paragraph() {
    let html = render_markdown_only("hello").unwrap();
    assert!(html.contains("<p>hello</p>"), "got: {}", html);
}

#[test]
fn renders_heading() {
    let html = render_markdown_only("# title").unwrap();
    assert!(
        html.contains("<h1") && html.contains(">title</h1>"),
        "got: {}",
        html
    );
}

#[test]
fn output_is_full_html_document() {
    let html = render_markdown_only("hi").unwrap();
    assert!(html.starts_with("<!doctype html>"));
    assert!(html.contains("<style>"));
    assert!(html.contains("</html>"));
}

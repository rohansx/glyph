use glyph_render::render_markdown_only;

#[test]
fn fenced_rust_gets_highlighted() {
    let src = "```rust\nfn main() {}\n```";
    let html = render_markdown_only(src).unwrap();
    // syntect emits inline style spans with `style=` attributes
    assert!(
        html.contains("style=") && html.contains("fn"),
        "got: {}",
        html
    );
}

#[test]
fn unknown_language_falls_back_to_plain() {
    let src = "```fakelang\nhello\n```";
    let html = render_markdown_only(src).unwrap();
    assert!(html.contains("<pre") && html.contains("hello"));
}

#[test]
fn lists_render_as_ul_li() {
    let src = "- one\n- two";
    let html = render_markdown_only(src).unwrap();
    assert!(html.contains("<ul>"));
    assert!(html.contains("<li>one</li>") || html.contains("<li>one"));
}

#[test]
fn tables_render() {
    let src = "| a | b |\n|---|---|\n| 1 | 2 |\n";
    let html = render_markdown_only(src).unwrap();
    assert!(html.contains("<table"));
    assert!(html.contains(">a<") || html.contains("> a <"));
    assert!(html.contains(">1<") || html.contains("> 1 <"));
}

#[test]
fn blockquotes_render() {
    let src = "> a quote";
    let html = render_markdown_only(src).unwrap();
    assert!(html.contains("<blockquote>"));
    assert!(html.contains("a quote"));
}

#[test]
fn inline_formatting_works() {
    let src = "**bold** and *italic* and `code`";
    let html = render_markdown_only(src).unwrap();
    assert!(html.contains("<strong>bold</strong>"));
    assert!(html.contains("<em>italic</em>"));
    assert!(html.contains("<code>code</code>"));
}

#[test]
fn links_render_with_href() {
    let src = "[hello](https://example.com)";
    let html = render_markdown_only(src).unwrap();
    assert!(html.contains("href=\"https://example.com\""));
    assert!(html.contains(">hello</a>"));
}

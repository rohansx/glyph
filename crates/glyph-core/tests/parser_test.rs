use glyph_core::parser::parse_markdown;

#[test]
fn parses_simple_paragraph() {
    let doc = parse_markdown("hello world").expect("parse ok");
    assert!(!doc.children().is_empty(), "doc should have children");
}

#[test]
fn detects_visual_admonition() {
    let src = "> [!visual] my-chart\n> some content";
    let doc = parse_markdown(src).expect("parse ok");
    let visuals = doc.find_visual_refs();
    assert_eq!(visuals, vec!["my-chart"]);
}

#[test]
fn detects_note_admonition() {
    let src = "> [!note]\n> heads up";
    let doc = parse_markdown(src).expect("parse ok");
    let callouts = doc.find_callouts();
    assert_eq!(callouts.len(), 1);
    assert_eq!(callouts[0].kind, "note");
}

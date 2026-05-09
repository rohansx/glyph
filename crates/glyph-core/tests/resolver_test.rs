use glyph_core::resolver::resolve_visuals;

#[test]
fn finds_unresolved_when_sidecar_missing_entry() {
    let md = "# x\n\n> [!visual] missing\n";
    let yaml = "visuals: {}\n";
    let report = resolve_visuals(md, yaml).unwrap();
    assert_eq!(report.unresolved, vec!["missing".to_string()]);
}

#[test]
fn detects_resolved_visual() {
    let md = "# x\n\n> [!visual] cmp\n";
    let yaml = "visuals:\n  cmp:\n    type: grid\n    cards: []\n";
    let report = resolve_visuals(md, yaml).unwrap();
    assert!(report.unresolved.is_empty());
    assert_eq!(report.resolved, vec!["cmp".to_string()]);
}

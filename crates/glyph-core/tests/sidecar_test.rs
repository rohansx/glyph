use glyph_core::sidecar::load_sidecar;
use glyph_core::Visual;

#[test]
fn loads_grid_visual() {
    let yaml = r#"
visuals:
  cmp:
    type: grid
    cols: 3
    cards:
      - title: a
        body: a body
      - title: b
        badge: selected
        body: b body
"#;
    let sc = load_sidecar(yaml).unwrap();
    let v = sc.visuals.get("cmp").expect("cmp visual present");
    match v {
        Visual::Grid(g) => {
            assert_eq!(g.cols, 3);
            assert_eq!(g.cards.len(), 2);
            assert_eq!(g.cards[0].title, "a");
            assert_eq!(g.cards[1].badge.as_deref(), Some("selected"));
        }
        _ => panic!("expected grid"),
    }
}

#[test]
fn loads_diagram_flow() {
    let yaml = r#"
visuals:
  flow1:
    type: diagram
    flow:
      - [a, b, edge1]
      - [b, c, edge2]
"#;
    let sc = load_sidecar(yaml).unwrap();
    let v = sc.visuals.get("flow1").unwrap();
    match v {
        Visual::Diagram(d) => {
            let edges = d.flow.as_ref().unwrap();
            assert_eq!(edges.len(), 2);
            assert_eq!(
                edges[0],
                ["a".to_string(), "b".to_string(), "edge1".to_string()]
            );
        }
        _ => panic!("expected diagram"),
    }
}

#[test]
fn rejects_unknown_visual_type() {
    let yaml = "visuals:\n  v:\n    type: unknown\n    cards: []\n";
    let err = load_sidecar(yaml).unwrap_err();
    let msg = format!("{:#}", err);
    // serde_yaml + serde untagged enums produce error messages with the type name
    assert!(
        msg.to_lowercase().contains("unknown") || msg.to_lowercase().contains("variant"),
        "expected 'unknown' or 'variant' in error; got: {}",
        msg
    );
}

#[test]
fn empty_sidecar_is_valid() {
    let sc = load_sidecar("visuals: {}").unwrap();
    assert!(sc.visuals.is_empty());
}

#[test]
fn loads_diff_visual() {
    let yaml = r#"
visuals:
  d:
    type: diff
    language: rust
    from: "fn a() {}"
    to: "fn b() {}"
"#;
    let sc = load_sidecar(yaml).unwrap();
    match sc.visuals.get("d").unwrap() {
        Visual::Diff(d) => {
            assert_eq!(d.from, "fn a() {}");
            assert_eq!(d.to, "fn b() {}");
            assert_eq!(d.language.as_deref(), Some("rust"));
        }
        _ => panic!("expected diff"),
    }
}

#[test]
fn loads_data_visual() {
    let yaml = r#"
visuals:
  t:
    type: data
    columns: [a, b]
    rows:
      - ["1", "2"]
      - ["3", "4"]
"#;
    let sc = load_sidecar(yaml).unwrap();
    match sc.visuals.get("t").unwrap() {
        Visual::Data(d) => {
            assert_eq!(d.columns, vec!["a".to_string(), "b".to_string()]);
            assert_eq!(d.rows.len(), 2);
            assert_eq!(d.rows[0][0], "1");
        }
        _ => panic!("expected data"),
    }
}

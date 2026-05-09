use glyph_components::diagram::to_mermaid_source;
use glyph_core::{Diagram, Visual};

#[test]
fn flow_diagram_emits_flowchart() {
    let v = Visual::Diagram(Diagram {
        flow: Some(vec![
            ["a".into(), "b".into(), "edge1".into()],
            ["b".into(), "c".into(), "edge2".into()],
        ]),
        sequence: None,
        state: None,
    });
    let mmd = to_mermaid_source(&v).unwrap();
    assert!(mmd.starts_with("flowchart"), "got: {}", mmd);
    assert!(mmd.contains("|edge1|"));
    assert!(mmd.contains("|edge2|"));
}

#[test]
fn sequence_diagram_emits_sequence() {
    let v = Visual::Diagram(Diagram {
        sequence: Some(vec![["client".into(), "server".into(), "request".into()]]),
        flow: None,
        state: None,
    });
    let mmd = to_mermaid_source(&v).unwrap();
    assert!(mmd.starts_with("sequenceDiagram"));
    assert!(mmd.contains("client->>server: request"));
}

#[test]
fn state_diagram_emits_state() {
    let v = Visual::Diagram(Diagram {
        state: Some(vec![["idle".into(), "running".into(), "start".into()]]),
        flow: None,
        sequence: None,
    });
    let mmd = to_mermaid_source(&v).unwrap();
    assert!(mmd.starts_with("stateDiagram-v2"));
    assert!(mmd.contains("idle --> running: start"));
}

#[test]
fn missing_subtype_errors() {
    let v = Visual::Diagram(Diagram {
        flow: None,
        sequence: None,
        state: None,
    });
    assert!(to_mermaid_source(&v).is_err());
}

#[test]
fn render_full_via_mmdc() {
    let v = Visual::Diagram(Diagram {
        flow: Some(vec![["a".into(), "b".into(), "x".into()]]),
        sequence: None,
        state: None,
    });
    // Skip if mmdc not present (or can't actually render — e.g. missing headless Chrome)
    if std::process::Command::new("mmdc")
        .arg("--version")
        .status()
        .map(|s| !s.success())
        .unwrap_or(true)
    {
        eprintln!("mmdc not available; skipping render_full_via_mmdc");
        return;
    }
    let html = match glyph_components::render_visual("d", &v) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("mmdc rendering unavailable in this environment ({e}); skipping");
            return;
        }
    };
    assert!(
        html.contains("<svg"),
        "got: {}",
        &html[..200.min(html.len())]
    );
    assert!(html.contains("data-visual=\"d\""));
}

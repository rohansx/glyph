use crate::Component;
use anyhow::{anyhow, Result};
use glyph_core::Visual;
use std::process::Command;

pub struct Diagram;

impl Component for Diagram {
    fn render(&self, name: &str, visual: &Visual) -> Result<String> {
        let mmd = to_mermaid_source(visual)?;
        let svg = render_via_mermaid_cli(&mmd)?;
        Ok(format!(
            r#"<figure class="visual visual-diagram" data-visual="{}">{}</figure>"#,
            html_escape(name),
            svg
        ))
    }
}

pub fn to_mermaid_source(visual: &Visual) -> Result<String> {
    let d = match visual {
        Visual::Diagram(d) => d,
        _ => return Err(anyhow!("not a diagram")),
    };
    if let Some(edges) = &d.flow {
        let mut s = String::from("flowchart LR\n");
        for [from, to, label] in edges {
            s.push_str(&format!(
                "  {} -->|{}| {}\n",
                sanitize_id(from),
                label,
                sanitize_id(to)
            ));
        }
        return Ok(s);
    }
    if let Some(msgs) = &d.sequence {
        let mut s = String::from("sequenceDiagram\n");
        for [from, to, label] in msgs {
            s.push_str(&format!(
                "  {}->>{}: {}\n",
                sanitize_id(from),
                sanitize_id(to),
                label
            ));
        }
        return Ok(s);
    }
    if let Some(transitions) = &d.state {
        let mut s = String::from("stateDiagram-v2\n");
        for [from, to, label] in transitions {
            s.push_str(&format!(
                "  {} --> {}: {}\n",
                sanitize_id(from),
                sanitize_id(to),
                label
            ));
        }
        return Ok(s);
    }
    Err(anyhow!("diagram missing flow/sequence/state"))
}

fn sanitize_id(s: &str) -> String {
    // Mermaid stateDiagram-v2 in particular rejects ids containing hyphens or
    // quotes. Normalise punctuation/whitespace to underscores so user-friendly
    // labels in the sidecar (e.g. "technical-eval", "client app") still parse.
    s.chars()
        .map(|c| match c {
            ' ' | '-' | '"' | '\'' => '_',
            c => c,
        })
        .collect()
}

fn render_via_mermaid_cli(mmd: &str) -> Result<String> {
    use std::io::Write;
    let dir = tempfile::tempdir()?;
    let in_path = dir.path().join("in.mmd");
    let out_path = dir.path().join("out.svg");
    {
        let mut f = std::fs::File::create(&in_path)?;
        f.write_all(mmd.as_bytes())?;
    }

    let status = Command::new("mmdc")
        .arg("-i")
        .arg(&in_path)
        .arg("-o")
        .arg(&out_path)
        .arg("-q")
        .status();

    match status {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(anyhow!(
                "mermaid-cli (mmdc) not found in PATH. Install: `npm i -g @mermaid-js/mermaid-cli`"
            ));
        }
        Err(e) => return Err(e.into()),
        Ok(s) if !s.success() => {
            return Err(anyhow!(
                "mmdc failed (exit {:?}); mermaid source was:\n{}",
                s.code(),
                mmd
            ));
        }
        Ok(_) => {}
    }

    let svg = std::fs::read_to_string(&out_path)?;
    Ok(strip_xml_decl(&svg))
}

fn strip_xml_decl(s: &str) -> String {
    if let Some(idx) = s.find("<svg") {
        s[idx..].to_string()
    } else {
        s.to_string()
    }
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

use crate::parser::parse_markdown;
use crate::sidecar::load_sidecar;
use anyhow::Result;

#[derive(Debug, Clone, Default)]
pub struct ResolveReport {
    pub resolved: Vec<String>,
    pub unresolved: Vec<String>,
}

pub fn resolve_visuals(md: &str, yaml: &str) -> Result<ResolveReport> {
    let doc = parse_markdown(md)?;
    let sc = load_sidecar(yaml)?;
    let names = doc.find_visual_refs();
    let mut resolved = Vec::new();
    let mut unresolved = Vec::new();
    for name in names {
        if sc.visuals.contains_key(&name) {
            resolved.push(name);
        } else {
            unresolved.push(name);
        }
    }
    Ok(ResolveReport {
        resolved,
        unresolved,
    })
}

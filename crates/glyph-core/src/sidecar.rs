use crate::schema::Visual;
use anyhow::{Context, Result};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Deserialize, Default)]
pub struct Sidecar {
    #[serde(default)]
    pub visuals: BTreeMap<String, Visual>,
}

pub fn load_sidecar(src: &str) -> Result<Sidecar> {
    serde_yaml::from_str(src).context("parsing sidecar yaml")
}

pub fn load_sidecar_for(md_path: &Path) -> Result<Option<Sidecar>> {
    let yaml_path = md_path.with_extension("glyph.yaml");
    if !yaml_path.exists() {
        return Ok(None);
    }
    let src = std::fs::read_to_string(&yaml_path)
        .with_context(|| format!("reading {}", yaml_path.display()))?;
    Ok(Some(load_sidecar(&src)?))
}

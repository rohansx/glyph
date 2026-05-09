use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    #[serde(default)]
    pub render: RenderConfig,
    #[serde(default)]
    pub markdown: MarkdownConfig,
    #[serde(default)]
    pub visuals: VisualsConfig,
    #[serde(default)]
    pub output: OutputConfig,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            render: RenderConfig::default(),
            markdown: MarkdownConfig::default(),
            visuals: VisualsConfig::default(),
            output: OutputConfig::default(),
        }
    }
}

#[derive(Debug, Deserialize, Clone)]
pub struct RenderConfig {
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_layout")]
    pub layout: String,
    #[serde(default = "default_true")]
    pub inline_assets: bool,
    #[serde(default)]
    pub also_produce: Vec<String>,
    #[serde(default = "default_true")]
    pub print_css: bool,
}
fn default_theme() -> String {
    "default".into()
}
fn default_layout() -> String {
    "doc".into()
}
fn default_true() -> bool {
    true
}

impl Default for RenderConfig {
    fn default() -> Self {
        RenderConfig {
            theme: default_theme(),
            layout: default_layout(),
            inline_assets: true,
            also_produce: vec![],
            print_css: true,
        }
    }
}

#[derive(Debug, Deserialize, Clone)]
pub struct MarkdownConfig {
    #[serde(default = "default_true")]
    pub github_admonitions: bool,
    #[serde(default = "default_true")]
    pub syntax_highlighting: bool,
    #[serde(default)]
    pub math: bool,
    #[serde(default = "default_true")]
    pub mermaid_passthrough: bool,
}
impl Default for MarkdownConfig {
    fn default() -> Self {
        MarkdownConfig {
            github_admonitions: true,
            syntax_highlighting: true,
            math: false,
            mermaid_passthrough: true,
        }
    }
}

#[derive(Debug, Deserialize, Clone)]
pub struct VisualsConfig {
    #[serde(default = "default_diagram_engine")]
    pub diagram_engine: String,
    #[serde(default = "default_grid_cols")]
    pub default_grid_cols: u32,
    #[serde(default = "default_true")]
    pub callout_icons: bool,
}
fn default_diagram_engine() -> String {
    "mermaid".into()
}
fn default_grid_cols() -> u32 {
    3
}
impl Default for VisualsConfig {
    fn default() -> Self {
        VisualsConfig {
            diagram_engine: default_diagram_engine(),
            default_grid_cols: default_grid_cols(),
            callout_icons: true,
        }
    }
}

#[derive(Debug, Deserialize, Clone)]
pub struct OutputConfig {
    #[serde(default = "default_output_dir")]
    pub output_dir: String,
}
fn default_output_dir() -> String {
    ".".into()
}
impl Default for OutputConfig {
    fn default() -> Self {
        OutputConfig {
            output_dir: default_output_dir(),
        }
    }
}

pub fn load_from_dir(dir: &std::path::Path) -> anyhow::Result<Config> {
    let path = dir.join("glyph.toml");
    if path.exists() {
        let src = std::fs::read_to_string(&path)?;
        Ok(toml::from_str(&src)?)
    } else {
        Ok(Config::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let c = Config::default();
        assert_eq!(c.render.theme, "default");
        assert_eq!(c.render.layout, "doc");
        assert!(c.render.inline_assets);
    }

    #[test]
    fn parses_toml() {
        let src = r#"
[render]
theme = "technical"
layout = "minimal"
inline_assets = false
"#;
        let c: Config = toml::from_str(src).unwrap();
        assert_eq!(c.render.theme, "technical");
        assert_eq!(c.render.layout, "minimal");
        assert!(!c.render.inline_assets);
    }
}

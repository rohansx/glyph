use serde::Deserialize;

/// One visual entry in the sidecar. Tagged union by `type`.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Visual {
    Grid(Grid),
    Diagram(Diagram),
    Diff(Diff),
    Data(Data),
    Island(Island),
}

#[derive(Debug, Deserialize)]
pub struct Grid {
    #[serde(default = "default_cols")]
    pub cols: u32,
    #[serde(default)]
    pub cards: Vec<Card>,
}
fn default_cols() -> u32 {
    3
}

#[derive(Debug, Deserialize)]
pub struct Card {
    pub title: String,
    pub badge: Option<String>,
    pub body: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct Diagram {
    pub flow: Option<Vec<[String; 3]>>,
    pub sequence: Option<Vec<[String; 3]>>,
    pub state: Option<Vec<[String; 3]>>,
}

#[derive(Debug, Deserialize)]
pub struct Diff {
    pub from: String,
    pub to: String,
    pub language: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Data {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

#[derive(Debug, Deserialize)]
pub struct Island {
    pub file: String,
}

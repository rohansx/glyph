use anyhow::Result;

pub fn list() -> Result<()> {
    println!("grid    \tcomparison cards");
    println!("diagram \tflow / sequence / state");
    println!("diff    \tinline syntax-highlighted diff");
    println!("data    \tstructured data table");
    println!("island  \tinteractive html");
    Ok(())
}

pub fn show(t: &str) -> Result<()> {
    let detail = match t {
        "grid" => "grid: { type: grid, cols: N, cards: [{ title, badge?, body }] }",
        "diagram" => {
            "diagram: { type: diagram, flow|sequence|state: [[from, to, label], ...] }"
        }
        "diff" => "diff: { type: diff, from, to, language? }",
        "data" => "data: { type: data, columns: [...], rows: [[...]] }",
        "island" => "island: { type: island, file: path }",
        _ => anyhow::bail!("unknown visual type: {}", t),
    };
    println!("{}", detail);
    Ok(())
}

pub fn schema(t: &str) -> Result<()> {
    let s = match t {
        "grid" => GRID,
        "diagram" => DIAGRAM,
        "diff" => DIFF,
        "data" => DATA,
        "island" => ISLAND,
        _ => anyhow::bail!("unknown visual type: {}", t),
    };
    println!("{}", s);
    Ok(())
}

const GRID: &str = r#"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "type": "object",
  "required": ["type", "cards"],
  "properties": {
    "type": {"const": "grid"},
    "cols": {"type": "integer", "minimum": 1, "maximum": 4, "default": 3},
    "cards": {
      "type": "array",
      "items": {
        "type": "object",
        "required": ["title", "body"],
        "properties": {
          "title": {"type": "string"},
          "badge": {"type": "string"},
          "body": {"type": "string"}
        }
      }
    }
  }
}"#;

const DIAGRAM: &str = r#"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "type": "object",
  "required": ["type"],
  "oneOf": [
    {"required": ["flow"]},
    {"required": ["sequence"]},
    {"required": ["state"]}
  ],
  "properties": {
    "type": {"const": "diagram"},
    "flow":     {"type": "array", "items": {"type": "array", "minItems": 3, "maxItems": 3, "items": {"type": "string"}}},
    "sequence": {"type": "array", "items": {"type": "array", "minItems": 3, "maxItems": 3, "items": {"type": "string"}}},
    "state":    {"type": "array", "items": {"type": "array", "minItems": 3, "maxItems": 3, "items": {"type": "string"}}}
  }
}"#;

const DIFF: &str = r#"{
  "type": "object",
  "required": ["type", "from", "to"],
  "properties": {
    "type": {"const": "diff"},
    "from": {"type": "string"},
    "to":   {"type": "string"},
    "language": {"type": "string"}
  }
}"#;

const DATA: &str = r#"{
  "type": "object",
  "required": ["type", "columns", "rows"],
  "properties": {
    "type": {"const": "data"},
    "columns": {"type": "array", "items": {"type": "string"}},
    "rows":    {"type": "array", "items": {"type": "array", "items": {"type": "string"}}}
  }
}"#;

const ISLAND: &str = r#"{
  "type": "object",
  "required": ["type", "file"],
  "properties": {
    "type": {"const": "island"},
    "file": {"type": "string"}
  }
}"#;

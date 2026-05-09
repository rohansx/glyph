use assert_cmd::Command;
use std::fs;
use tempfile::tempdir;

#[test]
fn render_produces_html_next_to_source() {
    let dir = tempdir().unwrap();
    let src_path = dir.path().join("foo.md");
    fs::write(&src_path, "# hello\n\nbody").unwrap();

    Command::cargo_bin("glyph")
        .unwrap()
        .arg("render")
        .arg(&src_path)
        .assert()
        .success();

    let out_path = dir.path().join("foo.html");
    let html = fs::read_to_string(out_path).unwrap();
    assert!(html.contains("<h1") && html.contains("hello"));
}

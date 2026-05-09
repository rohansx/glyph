use assert_cmd::Command;
use predicates::prelude::*;
use predicates::str::contains;

#[test]
fn visuals_list_shows_all_types() {
    Command::cargo_bin("glyph")
        .unwrap()
        .args(["visuals", "--list"])
        .assert()
        .success()
        .stdout(
            contains("grid")
                .and(contains("diagram"))
                .and(contains("diff")),
        );
}

#[test]
fn visuals_schema_grid_emits_json() {
    let out = Command::cargo_bin("glyph")
        .unwrap()
        .args(["visuals", "--schema", "grid"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let s = String::from_utf8(out).unwrap();
    let _: serde_json::Value = serde_json::from_str(s.trim()).expect("valid json");
    assert!(s.contains("cards"));
}

#[test]
fn visuals_schema_unknown_errors() {
    Command::cargo_bin("glyph")
        .unwrap()
        .args(["visuals", "--schema", "nope"])
        .assert()
        .failure()
        .stderr(contains("unknown visual type"));
}

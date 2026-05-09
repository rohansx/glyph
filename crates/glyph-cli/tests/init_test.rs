use assert_cmd::Command;
use tempfile::tempdir;

#[test]
fn init_scaffolds_files() {
    let dir = tempdir().unwrap();
    Command::cargo_bin("glyph")
        .unwrap()
        .current_dir(dir.path())
        .arg("init")
        .assert()
        .success();
    assert!(dir.path().join("glyph.toml").exists());
    assert!(dir.path().join(".claude/skills/glyph/SKILL.md").exists());
    assert!(dir.path().join(".glyph/themes").is_dir());
}

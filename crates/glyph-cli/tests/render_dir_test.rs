use assert_cmd::Command;
use std::fs;
use tempfile::tempdir;

#[test]
fn render_recursive_processes_all_md_files() {
    let dir = tempdir().unwrap();
    fs::create_dir(dir.path().join("sub")).unwrap();
    fs::write(dir.path().join("a.md"), "# a\n\nbody").unwrap();
    fs::write(dir.path().join("sub/b.md"), "# b\n\nbody").unwrap();

    Command::cargo_bin("glyph")
        .unwrap()
        .args(["render"])
        .arg(dir.path())
        .assert()
        .success();

    assert!(dir.path().join("a.html").exists());
    assert!(dir.path().join("sub/b.html").exists());
}

#[test]
fn skill_md_is_bundled() {
    let s = glyph_skill::SKILL_MD;
    assert!(s.contains("# glyph"));
    assert!(s.contains("trigger words"));
    assert!(s.contains("glyph visuals --schema"));
}

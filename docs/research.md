# research notes — v0.1 dependency choices

> recorded 2026-05-09. revisit if any of these become unmaintained or break.

## confirmed dependencies

| crate | version | role |
|---|---|---|
| markdown | 1.x | wooorm/markdown-rs; admonitions exposed as structured ast nodes |
| serde_yaml | 0.9 | sidecar parsing; comments not preserved (acceptable for v0.1) |
| serde_json | 1.x | json schema emission for `glyph visuals --schema` |
| clap | 4.x | cli arg parsing via derive macros |
| minijinja | 2.x | template engine for component renderers |
| syntect | 5.x | syntax highlighting for code fences |
| notify | 6.x | filesystem watcher for `glyph watch` |
| walkdir | 2.x | recursive directory traversal for `glyph render <dir>` |
| anyhow | 1.x | error type used throughout |
| thiserror | 2.x | typed errors at crate boundaries |
| toml | 0.8 | glyph.toml config loader |

## external tools

- **mermaid-cli** (`mmdc`): shell-out for v0.1 diagrams. install via `npm i -g @mermaid-js/mermaid-cli`. detected at runtime; missing-mmdc emits a clear install hint.
- **headless chrome**: deferred to v0.2 for pdf output.

## decisions

- **bundle** the default theme css via `include_str!` at compile time. no runtime asset loading in v0.1.
- **bundle** the SKILL.md via `include_str!` in `glyph-skill`. `glyph init` writes it to disk.
- **defer** native diagram svg rendering to v0.2. mermaid passthrough is the v0.1 contract.
- **single binary** distribution via cargo install for v0.1. homebrew tap and curl-installer come in v0.2.

## fixture sanity check

ran `python3 -c "import yaml; yaml.safe_load(open('examples/cloakpipe-roadmap.glyph.yaml'))"` — clean parse. our hand-written sidecar fixtures conform to standard yaml.

# architecture

> how glyph is built — the two-surface model, the crate layout, the rendering pipeline, the cli, and the config.

---

## the two-surface model (the core design decision)

a glyph project has, per document, two source files:

```
roadmap.md           ← human-readable prose (pure markdown)
roadmap.glyph.yaml   ← structured visuals (auto-managed by claude)
```

renders to:

```
roadmap.html         ← shareable, self-contained
```

### why two files

editing concerns are clean:

- prose changes touch `.md` only
- visual changes touch `.glyph.yaml` only
- cross-file edits happen only when prose mentions a visual by content

this matches what every codebase does (html / css / js, code / tests / docs). mixing structured data with prose in one file is exactly the failure mode that makes claude break adjacent structure on edits.

if a user genuinely prefers one file, `glyph squash` folds the yaml into frontmatter, `glyph unsquash` splits it back. config option in `glyph.toml` decides the default.

### the prose source — `<name>.md`

100% pure markdown. github renders it cleanly. callouts use github's native admonition syntax (`> [!NOTE]`, `> [!WARNING]`) which github already styles. visual references use the same admonition pattern (`> [!visual] name`) so they degrade as styled callouts in github saying "visual: name" — a meaningful hint for a github reader.

zero foreign syntax. no colons, no braces, no json blobs. claude edits prose by editing markdown lines.

### the structured sidecar — `<name>.glyph.yaml`

```yaml
visuals:
  go-to-market-comparison:
    type: grid
    cols: 3
    cards:
      - title: direct enterprise
        badge: rejected
        body: long sales cycles, requires SOC2

  data-flow:
    type: diagram
    flow:
      - [client app, glyph proxy, raw prompt]
      - [glyph proxy, vault, tokenize PII]

islands:
  pricing-tuner:
    file: islands/pricing-tuner.html
```

claude writes and edits this file directly. it's structured, schema-validated, easy for an agent to manipulate without breaking anything. the human rarely touches it but can if they want.

### the renderer

walks the markdown ast, hits each `> [!visual] name` block, looks up `name` in the sidecar, instantiates the appropriate component renderer (grid, diagram, etc.), inlines the resulting svg/html. emits one self-contained `.html` file.

---

## stack

| concern | choice |
|---|---|
| language | rust (edition 2021, msrv 1.75) |
| markdown parser | `markdown-rs` (wooorm) — full commonmark + github admonitions |
| yaml parser | `serde_yaml` |
| template engine | `minijinja` for component rendering |
| svg layout | native for `diagram` (force-directed for flow, sequential for sequence, graph-walk for state) — built on `usvg` for output |
| mermaid fallback | shell out to mermaid-cli when configured (v0.1 fallback for diagrams while native renderers stabilize) |
| theme | tailwind utilities precompiled into a single inlined stylesheet, shipped in the binary |
| island sandboxing | rendered html wraps `island` content in scoped css + same-origin iframe stub for js isolation |
| distribution | single static binary; cargo + homebrew + `curl \| sh` installer |

---

## crate layout

```
glyph/
├── crates/
│   ├── glyph-cli/          # binary, clap-based subcommands
│   ├── glyph-core/         # parser, ast, sidecar resolver
│   ├── glyph-components/   # built-in visual renderers
│   ├── glyph-render/       # html assembly, theme inlining
│   └── glyph-skill/        # claude code skill files (shipped in init)
├── examples/
│   ├── cloakpipe-roadmap.md
│   ├── cloakpipe-roadmap.glyph.yaml
│   ├── pr-explainer.md
│   └── architecture-review.md
└── docs/
    └── visual-spec.md
```

**responsibility split:**

- **glyph-cli** — argument parsing (clap), command dispatch. depends on everything below. small.
- **glyph-core** — markdown parsing, ast representation, sidecar loading + schema validation, the visual resolver pass. no html knowledge. testable in isolation.
- **glyph-components** — each visual type is a renderer trait impl. given a parsed yaml node, produces svg/html. no knowledge of the markdown source. swappable.
- **glyph-render** — orchestrates the pipeline, injects theme, assembles final html, optionally invokes headless chrome for pdf.
- **glyph-skill** — a directory of skill files copied to `.claude/skills/glyph/` by `glyph init`. zero rust code, just markdown templates.

---

## the rendering pipeline

```
.md source + .glyph.yaml sidecar
        │
        ▼
markdown-rs parse                ← full commonmark ast + admonitions
        │
        ▼
sidecar load + validate          ← yaml parsed, schema-checked
        │
        ▼
visual resolver pass             ← walks ast, finds > [!visual] blocks,
        │                          looks them up in sidecar, instantiates
        ▼
component render                 ← each visual produces svg or html
        │
        ▼
island sandbox pass              ← scoped css + js isolation
        │
        ▼
theme injection                  ← inlines compiled tailwind + fonts
        │
        ▼
html assembly                    ← single self-contained .html file
        │
        ▼
output to disk                   ← + optional pdf via headless chrome
```

typical render time for a 500-line glyph file with 6 visuals: **<100ms** on a modern laptop.

---

## cli surface

```
glyph init                       # scaffold .glyph/ + glyph.toml + skill
glyph render <file.md>           # produce <file.html> using sidecar if present
glyph render <file.md> -o <out>  # custom output path
glyph render <dir>               # recursive over a directory
glyph watch <path>               # auto-rebuild on save
glyph lint <file.md>             # validate sidecar, return line-precise errors
glyph squash <file.md>           # fold sidecar into frontmatter (single-file mode)
glyph unsquash <file.md>         # split frontmatter back into sidecar
glyph extract <file.md>          # pull existing mermaid/html blocks into a sidecar
glyph visuals --list             # show available visual types
glyph visuals --show <type>      # human-readable detail for one type
glyph visuals --schema <type>    # emit json schema for one type (machine-readable, agent-friendly)
glyph theme --list               # available themes
glyph version
```

---

## configuration — `glyph.toml`

```toml
[render]
theme = "default"           # default | minimal | technical | slides
                            # users can add custom themes in .glyph/themes/

layout = "doc"              # doc (sticky toc, default)
                            # | minimal (no toc, centered prose)
                            # | slides (split sections into pages)
                            # | two-column (toc + content side-by-side)

inline_assets = true        # true: fully self-contained (default, larger file)
                            # false: separate css/js next to html (smaller, less portable)

also_produce = ["pdf"]      # html (always) | pdf | png-thumbnail | docx (post-v1)

print_css = true            # include print stylesheet for nice cmd+p

[markdown]
github_admonitions = true   # render > [!note] etc. as styled callouts
syntax_highlighting = true  # use syntect for code fences
math = false                # render $...$ and $$...$$ via katex (post-v1)
mermaid_passthrough = true  # render ```mermaid blocks even outside glyph visuals

[visuals]
diagram_engine = "native"   # native (custom svg) | mermaid (fallback)
default_grid_cols = 3
callout_icons = true

[output]
output_dir = "."            # next to source (default)
                            # set to "build/" or "_site/" for separation

[skill]
prefer_markdown_over_visuals = "aggressive"  # aggressive | balanced | rich
```

**per-file overrides** via frontmatter:

```yaml
---
title: cloakpipe roadmap
glyph:
  theme: technical
  layout: two-column
---
```

config-driven means: the same `.md` source can render as a doc-style page, a slide deck, or a minimalist post — just by changing config or running with a flag. `glyph render --layout slides roadmap.md`.

---

## the html artifact

the rendered html is the whole product:

- a single self-contained `.html` file
- no external requests at runtime (fonts, css, js all inlined)
- works offline
- prints to pdf cleanly via `cmd+p` (print stylesheet included)
- mobile-responsive
- ~50-150kb typical, depending on diagram count

### default theme (non-negotiable for v0.1)

shipping one theme. the whole point is "doesn't look ai-slop." themes go in `.glyph/themes/` if a user wants to override.

design choices for the default:

- system font stack with fallback to inter
- max-width 720px for prose, full-width for diagrams and grids
- sticky table of contents on left (collapses on mobile)
- pinned `## tldr` section auto-detected and styled at top
- callout colors keyed to type (info=blue, warning=amber, risk=red, note=gray, tip=green)
- code blocks use syntect for syntax highlighting, inlined at render
- print-friendly css media query

---

## glyph as a plain markdown renderer

if a user has plain markdown with no `glyph.yaml` sidecar, `glyph render foo.md` still works. it just produces a polished html version of the markdown — github admonitions styled, code blocks syntax-highlighted, mermaid blocks rendered, sticky toc generated, print css applied.

this is the entry-level use case. you can drop glyph into a folder of existing markdown notes and get a nice browsable site without writing a single directive. directives are the upgrade path for when prose isn't enough.

---

## related docs

- [visual-spec](./visual-spec.md) — sidecar schema and the visual catalog
- [plan](./plan.md) — implementation order and vertical slices
- [phases](./phases.md) — what ships when
- [risks](./risks.md) — what could kill this

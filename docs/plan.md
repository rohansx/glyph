# implementation plan

> shipping order, vertical slices, what to build first today.

---

## the rule: vertical slices, end to end

not "build everything, then ship." each step produces a runnable artifact you can hold and decide whether to keep going.

```
parser → renderer → theme → cli → skill → first visual → second visual → ...
```

---

## what to build first, today

a single shell of `glyph render` that takes a plain markdown file (no sidecar) and produces a polished html with the default theme. **no visuals yet, no sidecar, no directives.**

if that feels good — the api shape, render speed, visual output quality of the default theme — keep going. add the sidecar resolver. add one visual type. then the next.

if it doesn't feel good after that single shell, **the theme isn't ready and more code won't fix that.** stop and rebuild the theme.

---

## slice 0 — research & reuse (a few hours)

before writing rust:

- search github + crates.io for existing markdown-to-html renderers with admonition support. evaluate at least 3 (e.g. `pulldown-cmark` + custom, `comrak`, `markdown-rs`)
- read the spec for github admonitions (`> [!NOTE]` etc.) and confirm the chosen parser exposes them as a structured node, not raw blockquote text
- pick one mermaid-cli wrapper or commit to shelling out directly
- pick `usvg` (or alternative) for svg output and verify it produces clean files
- decide on `minijinja` vs alternatives for the component template engine

**deliverable**: a 1-page note in `docs/research.md` recording the choices and why.

---

## slice 1 — markdown-only render (day 1)

**goal**: `glyph render foo.md` → `foo.html` that opens in chrome and looks better than github.

scope:

- new cargo workspace with `glyph-cli`, `glyph-core`, `glyph-render`
- `glyph-core`: parse markdown into ast (markdown-rs), preserve admonitions
- `glyph-render`: walk ast, emit html, inline a default stylesheet
- `glyph-cli`: clap-based binary with one subcommand: `render`
- the default theme — **30%+ of the build budget for this slice goes here.** sticky toc, callout styling, code block syntax highlighting (syntect), system fonts, max-width prose with full-width visuals, print css.

deliverable: a single `.html` file from the included example markdown. open it in chrome. send a screenshot to a friend. ask if it looks like an "ai-slop" doc. iterate until "no."

**if this slice doesn't feel good, stop here.**

---

## slice 2 — sidecar + first visual (day 2)

**goal**: rendering a `.md` with a `.glyph.yaml` sidecar produces a polished html with at least one grid visual.

scope:

- `glyph-core`: sidecar yaml loader + schema validation (serde_yaml)
- the visual resolver pass: walk ast, find `> [!visual] name` admonitions, look up name in sidecar, dispatch to component
- `glyph-components` crate with first visual: `grid` (the simplest)
- `minijinja` template + matching default-theme css

deliverable: render a markdown file with one `> [!visual] grid-name` block and confirm the html has a styled card grid in that position.

---

## slice 3 — diagram (day 3)

**goal**: a `> [!visual]` of type `diagram` renders a flow diagram via mermaid passthrough.

scope:

- `diagram` component renderer
- shell out to mermaid-cli; embed the resulting svg inline
- handle the missing-mermaid-cli case with a clear error
- v0.1 only needs flow; sequence and state can be added in v0.2 or via the native renderer later

deliverable: a glyph file with a flow diagram renders end to end.

---

## slice 4 — cli rounded out (day 3-4)

scope:

- `glyph init`: scaffold `.glyph/`, `glyph.toml`, `.claude/skills/glyph/SKILL.md`
- `glyph watch <path>`: filesystem watcher, debounce, auto-rebuild
- `glyph render <dir>`: recursive
- `glyph visuals --list` and `glyph visuals --schema <type>` — emit json schemas for each visual type so claude can ingest them. promoted from v1.0 brainstorm.
- `glyph.toml` config loader with frontmatter overrides

deliverable: the dev-loop is `glyph watch ./` in one terminal, edit in another, browser auto-refresh comes for free if you use a second tool (out of scope for v0.1). claude has access to canonical visual schemas via `glyph visuals --schema grid`.

---

## slice 5 — claude skill (day 4)

scope:

- the ~40-line `SKILL.md` covering trigger words, file structure, prose rules, sidecar schema, "when to use a visual" decision tree, post-generation step
- shipped at `.claude/skills/glyph/SKILL.md` after `glyph init`

eval harness (lightweight):

- 5-10 representative prompts ("write a roadmap for X", "explain this PR", etc.)
- run claude code against each, manually grade: did it use the right structure? did it over-reach for visuals? did it run `glyph render`?
- iterate the skill file based on failures

deliverable: claude does the right thing on at least 4 of 5 reference prompts.

---

## slice 6 — example doc (day 5)

scope:

- write the cloakpipe roadmap as a glyph (the spec's running example)
- render it, screenshot it, put it on the readme

deliverable: a published example that doubles as a smoke test.

---

## buffer & polish (day 6-7)

- bug fixes from real use
- one more visual if v0.1 budget allows (probably `diff`)
- readme + install instructions (`cargo install glyph`)
- ci: build + test on linux/mac

---

## explicit non-goals for v0.1

these are tempting but **out of scope**:

- the native diagram renderer (mermaid passthrough is fine)
- pdf output
- vscode extension
- multiple themes
- island sandboxing (defer until there's a real island use case)
- mcp server
- hot reload server
- `lint` / `squash` / `unsquash` / `extract`

---

## development workflow

per `~/.claude/rules/common/development-workflow.md`:

1. **plan** (this doc + spec)
2. **tdd** — write tests first for `glyph-core` (parser, resolver). component renderers can be golden-snapshot tested on rendered html
3. **code review** before each merge to main
4. **commit** with conventional-commit messages

aim for **80%+ test coverage** on `glyph-core`. components are fine at 60%+ with snapshot tests.

---

## related docs

- [phases](./phases.md) — what comes after v0.1
- [architecture](./architecture.md) — what the code looks like
- [risks](./risks.md) — what could kill this

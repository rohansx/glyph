# glyph

> turn the docs your agent writes into something worth reading

---

## what is this

glyph is a small rust cli + claude code skill that does two things:

1. **renders any plain markdown file to a polished, self-contained html file** that opens in any browser, prints cleanly to pdf, and looks good without you touching css.

2. **adds a structured "visuals" sidecar** for the cases where prose alone isn't enough — diagrams, comparison grids, callouts, interactive widgets. visuals live in a separate `.glyph.yaml` file. the markdown source stays pure markdown.

the source files stay readable. the rendered html is shareable. claude can edit prose and visuals independently without breaking either. configurable via a project-level `glyph.toml`.

---

## the problem this solves

agents now write the docs. humans review them. markdown was designed for humans writing for humans — when one end becomes an agent, the equilibrium breaks:

- claude writes 500-line markdown specs. nobody reads past line 100.
- claude tries to draw architecture diagrams in ascii. they look terrible.
- claude can't render colors, interactive sliders, side-by-side comparisons inline.
- you can't easily share `.md` files — browsers don't render them, slack mangles them.

the trq212 (claude code team) post argues for full html artifacts. he's right about the problem. but full html costs 2-4x slower generation, noisy diffs, harder incremental edits by claude, and 5-10x more tokens for equivalent richness.

glyph's bet: keep the markdown source pure, push structured visual data to a sidecar, and ship a renderer that produces an html artifact as good as the hand-written kind.

---

## who this is for

primary: developers using claude code who generate specs, plans, pr explainers, research summaries, or strategy docs frequently and want them readable and shareable.

secondary: anyone with plain markdown they want rendered to a polished standalone html file without setting up a static site generator.

not for: blog posts, books, or anything where github's native markdown render is already the right answer.

---

## the two surfaces (the core design decision)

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

### the prose source — `roadmap.md`

```markdown
# cloakpipe strategic roadmap

## tldr

three-phase plan: pilot with venice (q2), expand to 3-5 design partners
(q3), open paid hosted tier (q4). target $500k arr by eoy.

## current state

cloakpipe v0.9 is shipped. 8-crate rust codebase, mcp server, encrypted
vault, sveltekit dashboard. grayscale ventures starred the repo.

## go-to-market

we considered three approaches.

> [!visual] go-to-market-comparison

direct enterprise sales were rejected for the long cycles. b2b2b through
ai companies was selected because they own the regulated-industry
relationships and we provide the rails. pure oss-only had no revenue path.

## architecture

the proxy sits between the client app and the llm.

> [!visual] data-flow

every prompt is tokenized in the vault before being forwarded. responses
are detokenized on the way back.

> [!risk]
> venice may push back on revenue share. prepare flat-fee fallback.

## phase 1: venice pilot (q2)

[... regular markdown prose continues ...]
```

100% pure markdown. github renders it cleanly. callouts use github's native admonition syntax (`> [!NOTE]`, `> [!WARNING]`) which github already styles. visual references use the same admonition pattern (`> [!visual] name`) so they degrade as styled callouts in github saying "visual: name" — a meaningful hint for a github reader.

zero foreign syntax. no colons, no braces, no json blobs. claude edits prose by editing markdown lines.

### the structured sidecar — `roadmap.glyph.yaml`

```yaml
visuals:
  go-to-market-comparison:
    type: grid
    cols: 3
    cards:
      - title: direct enterprise
        badge: rejected
        body: long sales cycles, requires SOC2
      - title: b2b2b via ai companies
        badge: selected
        body: ai cos own the relationships, we provide the rails
      - title: oss-only
        badge: rejected
        body: no revenue path

  data-flow:
    type: diagram
    flow:
      - [client app, glyph proxy, raw prompt]
      - [glyph proxy, vault, tokenize PII]
      - [glyph proxy, LLM, pseudonymized prompt]
      - [LLM, glyph proxy, response]
      - [glyph proxy, client app, detokenized response]

islands:
  pricing-tuner:
    file: islands/pricing-tuner.html
```

claude writes and edits this file directly. it's structured, schema-validated, easy for an agent to manipulate without breaking anything. the human rarely touches it but can if they want.

### the renderer

walks the markdown ast, hits each `> [!visual] name` block, looks up `name` in the sidecar, instantiates the appropriate component renderer (grid, diagram, etc.), inlines the resulting svg/html. emits one self-contained `.html` file.

---

## visual types (v0.1)

| type | purpose | yaml shape |
|---|---|---|
| `grid` | comparison cards | cols + list of cards (title, badge, body) |
| `diagram` | flow / sequence / state | type-specific (flow: list of edges; sequence: list of messages; state: list of transitions) |
| `diff` | inline syntax-highlighted diff | from / to strings, optional language |
| `data` | structured data table | rows / columns / cells |
| `island` | interactive html | path to a separate html file |

each has a json schema. `glyph lint` validates the sidecar against the schema and reports line-precise errors.

native markdown handles the rest:

| markdown construct | role |
|---|---|
| github admonitions (`> [!note]`, `> [!warning]`, `> [!risk]`) | callouts — no glyph directive needed |
| `<details>` / `<summary>` | collapsible sections |
| code fences | code blocks (rendered with syntax highlighting) |
| tables | tabular data (use a `data` visual only when you need fancier rendering) |
| frontmatter | metadata (title, date, author) |

design principle: **only add a glyph visual when plain markdown can't carry the meaning.** the skill file enforces this hard.

---

## html generation — yes, configurable, central feature

the rendered html is the whole product. it's:

- a single self-contained `.html` file
- no external requests at runtime (fonts, css, js all inlined)
- works offline
- prints to pdf cleanly via `cmd+p` (print stylesheet included)
- mobile-responsive
- ~50-150kb typical, depending on diagram count

what you can configure (`glyph.toml`):

```toml
[render]
# theme controls visual style
theme = "default"           # default | minimal | technical | slides
                            # users can add custom themes in .glyph/themes/

# layout controls page structure
layout = "doc"              # doc (default, with sticky toc)
                            # | minimal (no toc, centered prose)
                            # | slides (split sections into pages)
                            # | two-column (toc + content side-by-side)

# how the html is assembled
inline_assets = true        # true: fully self-contained (default, larger file)
                            # false: separate css/js next to html (smaller, less portable)

# extra outputs alongside html
also_produce = ["pdf"]      # html (always) | pdf | png-thumbnail | docx (post-v1)

# print behavior
print_css = true            # include print stylesheet for nice cmd+p

[markdown]
# how to handle plain markdown features
github_admonitions = true   # render > [!note] etc. as styled callouts
syntax_highlighting = true  # use syntect for code fences
math = false                # render $...$ and $$...$$ via katex (post-v1)
mermaid_passthrough = true  # render ```mermaid blocks even outside glyph visuals

[visuals]
# directive-level defaults
diagram_engine = "native"   # native (custom svg) | mermaid (fallback)
default_grid_cols = 3
callout_icons = true

[output]
# where rendered files go
output_dir = "."            # next to source (default)
                            # set to "build/" or "_site/" for separation

[skill]
# claude code skill behavior
prefer_markdown_over_visuals = "aggressive"  # aggressive | balanced | rich
                                              # controls how often claude reaches for visuals
```

per-file overrides via frontmatter:

```yaml
---
title: cloakpipe roadmap
glyph:
  theme: technical
  layout: two-column
---
```

config-driven means: the same `.md` source can render as a doc-style page, a slide deck, or a minimalist post — just by changing config or running with a flag. `glyph render --layout slides roadmap.md`.

### "glyph as a plain markdown renderer"

if a user has plain markdown with no `glyph.yaml` sidecar, `glyph render foo.md` still works. it just produces a polished html version of the markdown — github admonitions styled, code blocks syntax-highlighted, mermaid blocks rendered, sticky toc generated, print css applied.

this is the entry-level use case. you can drop glyph into a folder of existing markdown notes and get a nice browsable site without writing a single directive. directives are the upgrade path for when prose isn't enough.

---

## product flow

### setup (one-time)

```bash
cargo install glyph        # or brew install glyph
glyph init                 # in your project: scaffolds .glyph/ + glyph.toml
                           # also installs .claude/skills/glyph/
```

after this:

- `glyph.toml` exists with default config
- `.glyph/themes/` has the default theme
- `.glyph/components/` has the built-in component renderers (grid, diagram, diff, data)
- `.claude/skills/glyph/SKILL.md` is installed

### generating

you, in claude code:

> "write a strategic roadmap for cloakpipe covering the next 3 phases. include a comparison of go-to-market options and a diagram of the data flow. save as a glyph."

claude:

1. reads `.claude/skills/glyph/SKILL.md` (auto-triggers on "glyph" or "spec" / "roadmap" / "explainer")
2. writes `cloakpipe-roadmap.md` (pure prose with `> [!visual] name` markers)
3. writes `cloakpipe-roadmap.glyph.yaml` (the structured visuals)
4. runs `glyph render cloakpipe-roadmap.md`
5. tells you the rendered `.html` is ready

you open `cloakpipe-roadmap.html` in chrome.

### iterating

you: *"expand phase 2 with venice details"*
claude edits `roadmap.md` only. re-renders.

you: *"change the comparison to 4 options instead of 3"*
claude edits `roadmap.glyph.yaml` only. re-renders.

you: *"rename the second go-to-market option to 'enterprise direct'"*
the only case both files touch (prose mentions it, sidecar has the title). claude edits both. re-renders.

with `glyph watch ./` running in another terminal, every edit auto-rebuilds. you don't think about render after that.

### sharing

upload the `.html` to s3, vercel, github pages, or any static host. send the link. recipient opens in any browser, no setup. fully self-contained.

---

## graceful degradation

| viewer | what they see |
|---|---|
| github web | full markdown render. `> [!visual] name` shows as a styled "visual: name" callout — clear hint that a chart belongs there. callouts (`> [!note]`, `> [!warning]`, `> [!risk]`) render natively. |
| vscode default md preview | same as github |
| vscode + glyph extension (post-v1) | live render preview pane |
| slack/discord paste | markdown body renders; visual markers show as plain quoted text. skim-readable. |
| chrome opening the rendered `.html` | full polished render — the canonical path |
| `cmd+p` from the html | clean printed pdf |

the `.md` is the editable source. the `.html` is the canonical artifact. the sidecar is for claude. no viewer needs to learn glyph — the rendered html is just html.

---

## technical specification

### stack

- **language:** rust (edition 2021, msrv 1.75)
- **markdown parser:** `markdown-rs` (wooorm) — full commonmark + github admonitions
- **yaml parser:** `serde_yaml`
- **template engine:** `minijinja` for component rendering
- **svg layout:** native for `diagram` (force-directed for flow, sequential for sequence, graph-walk for state) — built on `usvg` for output
- **mermaid fallback:** shell out to mermaid-cli when configured (v0.1 fallback for diagrams while native renderers stabilize)
- **theme:** tailwind utilities precompiled into a single inlined stylesheet, shipped in the binary
- **island sandboxing:** rendered html wraps `island` content in scoped css + same-origin iframe stub for js isolation
- **distribution:** single static binary; cargo + homebrew + `curl | sh` installer

### crate layout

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

### cli surface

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
glyph visuals --list             # show available visual types + schemas
glyph visuals --show <type>      # detail for one type
glyph theme --list               # available themes
glyph version
```

### the rendering pipeline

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

typical render time for a 500-line glyph file with 6 visuals: <100ms on a modern laptop.

### the claude code skill

ships at `.claude/skills/glyph/SKILL.md` after `glyph init`. ~40 lines, under 2% of context.

abbreviated content:

```markdown
# glyph

use when generating a doc the user will read and share — specs, roadmaps,
pr explainers, research reports, plans, strategy docs. trigger words:
"glyph," "spec," "roadmap," "explainer," "report," "plan," "save as a doc."

## file structure
write two files when visuals are needed:
- <name>.md — pure markdown prose
- <name>.glyph.yaml — structured visuals

if no visuals are needed, just write the .md.

## prose source rules
- pure commonmark
- callouts use github admonitions: > [!note], > [!warning], > [!risk]
- visuals are referenced inline as: > [!visual] visual-name
- never embed json, custom directives, or html in the .md (use the sidecar)

## when to use a visual instead of prose
- comparing 3+ options that aren't a flat table → grid
- explaining a flow / sequence / state machine → diagram
- showing before/after code or text → diff
- structured data the user will edit or you'll re-read → data
- interactive sliders, custom editors, copy-as-prompt → island
- otherwise: plain markdown. lists, tables, blockquotes, code fences first.

## sidecar schema (visuals key)
- grid: { type: grid, cols: N, cards: [{ title, badge?, body }] }
- diagram: { type: diagram, flow|sequence|state: [...] }
- diff: { type: diff, from, to, language? }
- data: { type: data, columns: [...], rows: [[...]] }
- island: { type: island, file: "path.html" }

## after generating
run `glyph render <file>.md` via bash. mention the rendered .html path.
do not show html content inline.

## editing
- prose changes → edit .md only
- visual changes → edit .glyph.yaml only
- cross-cutting (renaming a thing mentioned in both) → edit both,
  keep names consistent

## bias
prefer plain markdown. visuals are the exception, not the default.
a typical doc has 0-3 visuals, not 6+.
```

### default theme

ships one theme. non-negotiable for v0.1 — the whole point is "doesn't look ai-slop." themes go in `.glyph/themes/` if a user wants to override.

design choices for the default:

- system font stack with fallback to inter
- max-width 720px for prose, full-width for diagrams and grids
- sticky table of contents on left (collapses on mobile)
- pinned `## tldr` section auto-detected and styled at top
- callout colors keyed to type (info=blue, warning=amber, risk=red, note=gray, tip=green)
- code blocks use syntect for syntax highlighting, inlined at render
- print-friendly css media query

### performance & token economics

| metric | glyph | full html (trq style) | plain markdown |
|---|---|---|---|
| generation tokens (500-line doc, 6 visuals) | ~3500 | ~12000 | ~2800 (no visuals) |
| generation time (claude opus 4.7) | ~25s | ~75s | ~20s |
| diff size for prose edit | small (md lines) | medium-large | small |
| diff size for visual edit | small (yaml lines) | large (full svg replacement) | n/a |
| viewable in github raw | yes (full prose, hinted visuals) | partial | yes |
| viewable in browser as html | yes (after render) | yes | no |

token saving comes from sidecar visuals passing ~50-token yaml configs to templates that render 600+ tokens of svg client-side. the agent never writes svg.

---

## development plan

### v0.1 — minimum viable (target: 1 week)

- [ ] crate scaffolding, ci, cargo workspace
- [ ] markdown-rs integration + admonition handling
- [ ] sidecar yaml loader + schema validation
- [ ] visual resolver (find `> [!visual]` blocks, look up in sidecar)
- [ ] 3 visuals: grid, callout-via-admonitions, diagram (mermaid passthrough as fallback)
- [ ] single default theme (most-of-design-budget item)
- [ ] cli: init, render, watch
- [ ] glyph.toml config loader with sensible defaults
- [ ] claude code skill file
- [ ] one shipped example: cloakpipe roadmap as glyph

### v0.2 — feature complete

- [ ] remaining visuals: diff, data, island
- [ ] native diagram svg renderer (replaces mermaid fallback)
- [ ] glyph lint with line-precise errors
- [ ] glyph squash / unsquash / extract
- [ ] homebrew tap, install script
- [ ] 3 example glyphs hosted on github pages
- [ ] pdf output via headless chrome

### v0.3 — polish

- [ ] vscode extension with live preview pane
- [ ] custom theme support + 3 ships themes (technical, slides, minimal)
- [ ] mcp server: `glyph` tool callable from any mcp client
- [ ] `glyph serve` (local http server with hot reload)
- [ ] launch on hn

### post-launch (driven by usage)

- prompt-back blocks (rendered html includes a "copy as prompt" button)
- stable section ids surviving heading renames
- multi-glyph site mode (link many glyph files into a static site like mdbook)
- math support via katex
- collaborative cursors (via crdt) for shared editing

---

## what could kill this

- **adoption inertia.** "yet another markdown variant" projects die. mitigation: positioning is "claude code workflow tool" + "polished markdown renderer," not "format." users see `.md` files and `.html` outputs — the sidecar is invisible if they don't have visuals.
- **claude not reaching for the format consistently.** the skill file is the make-or-break component. v0.1 ships with thorough skill examples and a small test harness measuring how often claude picks the right structure for representative prompts.
- **default theme looking ai-slop.** the only unfixable failure mode. mitigation: spend 30%+ of build time on this; get external eyes (vaibhav, claude code mumbai friends) to review before launch.
- **diagram quality.** native svg generation is the technically hardest part. mitigation: ship v0.1 with mermaid passthrough; replace with custom layouts in v0.2 only after the workflow is validated.

---

## why ship this

- solves a real problem rohan hits weekly (long claude-generated specs nobody reads)
- fits the cloakpipe / primd / clipd / workz pattern — small daemon-shaped tool, single binary, oss
- shows up well on hn and developer twitter
- natural follow-on to claude code mumbai presence and the broader skills ecosystem
- if it works, it's a useful tool for hundreds of devs immediately
- if it doesn't take over the world, it's still a 1-week investment in a personal tool that improves your own workflow

---

## what i'd build first, today

a single shell of `glyph render` that takes a plain markdown file (no sidecar) and produces a polished html with the default theme. no visuals yet, no sidecar, no directives.

if that feels good — the api shape, render speed, visual output quality of the default theme — keep going. add the sidecar resolver. add one visual type. then the next.

if it doesn't feel good after that single shell, the theme isn't ready and more code won't fix that.

shipping order: parser → renderer → theme → cli → skill → first visual → second visual → ... not "build everything, then ship." vertical slices, end to end.

---

*written 2026-05-09. revisions welcome.*

# visual spec

> the sidecar format, the visual catalog, the rules for when to use a visual at all, and the claude code skill that enforces them.

---

## the editing model

a glyph project has, per document, two source files:

- `<name>.md` — pure markdown prose, with `> [!visual] name` references inline
- `<name>.glyph.yaml` — structured visuals, keyed by name

**editing rules:**

- prose changes touch `.md` only
- visual changes touch `.glyph.yaml` only
- cross-cutting changes (renaming a thing mentioned in both) touch both — keep names consistent

never embed json, custom directives, or html in the `.md`. all structured data lives in the sidecar.

---

## the markdown surface

100% pure commonmark plus github admonitions. no foreign syntax.

| markdown construct | role |
|---|---|
| `> [!note]` / `> [!warning]` / `> [!tip]` / `> [!risk]` | callouts — no glyph directive needed |
| `> [!visual] name` | reference to a sidecar visual by name (the only glyph-specific marker) |
| `<details>` / `<summary>` | collapsible sections |
| code fences (```` ```lang ````) | code blocks (rendered with syntax highlighting) |
| tables | tabular data (use a `data` visual only when you need fancier rendering) |
| frontmatter | metadata (title, date, author, glyph overrides) |

**design principle**: only add a glyph visual when plain markdown can't carry the meaning. the skill file enforces this hard.

---

## visual catalog (v0.1)

| type | purpose | yaml shape |
|---|---|---|
| `grid` | comparison cards | cols + list of cards (title, badge, body) |
| `diagram` | flow / sequence / state | type-specific (flow: list of edges; sequence: list of messages; state: list of transitions) |
| `diff` | inline syntax-highlighted diff | from / to strings, optional language |
| `data` | structured data table | rows / columns / cells |
| `island` | interactive html | path to a separate html file |

each has a json schema. `glyph lint` validates the sidecar against the schema and reports line-precise errors.

---

## sidecar schemas (canonical)

### grid

```yaml
visuals:
  go-to-market-comparison:
    type: grid
    cols: 3                       # int, 1..=4 typical
    cards:
      - title: direct enterprise  # required, string
        badge: rejected           # optional, string — styled chip
        body: long sales cycles, requires SOC2  # required, string (commonmark allowed)
      - title: b2b2b via ai companies
        badge: selected
        body: ai cos own the relationships, we provide the rails
      - title: oss-only
        badge: rejected
        body: no revenue path
```

### diagram

three diagram subtypes, distinguished by which key is present (`flow`, `sequence`, or `state`).

**flow** — a directed graph of nodes and edges:

```yaml
visuals:
  data-flow:
    type: diagram
    flow:
      - [client app, glyph proxy, raw prompt]      # [from, to, label]
      - [glyph proxy, vault, tokenize PII]
      - [glyph proxy, LLM, pseudonymized prompt]
      - [LLM, glyph proxy, response]
      - [glyph proxy, client app, detokenized response]
```

**sequence** — temporal ordering between participants:

```yaml
visuals:
  oauth-handshake:
    type: diagram
    sequence:
      - [user, app, click sign in]
      - [app, idp, redirect with state]
      - [idp, user, auth challenge]
      - [user, idp, credentials]
      - [idp, app, code]
      - [app, idp, exchange code]
      - [idp, app, access token]
```

**state** — state machine transitions:

```yaml
visuals:
  job-lifecycle:
    type: diagram
    state:
      - [queued, running, picked up by worker]
      - [running, succeeded, exit 0]
      - [running, failed, exit non-zero]
      - [failed, queued, retry]
      - [running, cancelled, user abort]
```

### diff

```yaml
visuals:
  config-change:
    type: diff
    language: toml         # optional — drives syntax highlighting
    from: |
      [render]
      theme = "default"
    to: |
      [render]
      theme = "technical"
      layout = "two-column"
```

### data

```yaml
visuals:
  pricing-table:
    type: data
    columns: [tier, monthly, included]
    rows:
      - ["free", "$0", "100 renders/mo"]
      - ["pro", "$19", "5,000 renders/mo"]
      - ["team", "$99", "unlimited + sso"]
```

**rule**: cells in `data.rows` (and the per-edge labels in `diagram.flow`/`sequence`/`state`) must be quoted strings whenever they contain `[`, `]`, `,`, `:`, `#`, or leading whitespace. yaml flow style parses these as syntax. unquoted cells are allowed for plain alphanumeric content. `glyph lint` will reject ambiguous unquoted cells with a line-precise error.

### island

```yaml
islands:                       # note: top-level key, separate from visuals
  pricing-tuner:
    file: islands/pricing-tuner.html   # path relative to the .md file
```

islands are escape-hatch html with their own scoped css and a same-origin iframe stub for js isolation. **use sparingly** — every island is potential render breakage and an audit liability for sharing.

---

## when to use a visual instead of prose

the skill file's decision tree, in order:

1. **comparing 3+ options** that aren't a flat table → `grid`
2. **explaining a flow / sequence / state machine** → `diagram`
3. **showing before/after code or text** → `diff`
4. **structured data** the user will edit or you'll re-read → `data`
5. **interactive sliders, custom editors, copy-as-prompt** → `island`
6. **otherwise**: plain markdown. lists, tables, blockquotes, code fences first.

**bias**: a typical doc has **0-3 visuals, not 6+.** if you reach for a fourth, ask whether the doc is over-engineered.

---

## the claude code skill

ships at `.claude/skills/glyph/SKILL.md` after `glyph init`. ~40 lines, under 2% of context.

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

### skill behavior config

`glyph.toml` lets users tune how often the skill reaches for visuals:

```toml
[skill]
prefer_markdown_over_visuals = "aggressive"  # | "balanced" | "rich"
```

- **aggressive** (default): visuals are exceptional. typical doc has 0-2.
- **balanced**: 2-4 visuals per doc, where the doc is structured.
- **rich**: visuals are encouraged, 4-8 per doc. for slide-style decks.

---

## graceful degradation

the `> [!visual] name` marker is itself a github admonition, so when github (or any commonmark renderer that supports admonitions) sees the source `.md`, it shows a styled callout reading "visual: name" — a meaningful hint that a chart belongs there but couldn't render.

callouts (`> [!note]`, `> [!warning]`, `> [!risk]`) render natively in github with their built-in styling.

**no viewer needs to learn glyph.** the rendered html is just html. the source markdown is just markdown.

---

## related docs

- [architecture](./architecture.md) — how the renderer assembles all this
- [product-overview](./product-overview.md) — why two surfaces in the first place
- [plan](./plan.md) — implementation order for visuals

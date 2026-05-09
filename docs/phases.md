# phases

> what ships when. tick boxes as you go.

---

## v0.1 — minimum viable

**target: 1 week**
**goal: a single shell of `glyph render` that turns plain markdown into polished html. one default theme. one example doc. claude can use it via the skill file.**

success criteria:

- `glyph render foo.md` produces `foo.html` that opens in chrome and looks better than github's render
- the cloakpipe roadmap example renders at <100ms with at least one grid + one diagram
- claude code, given the skill file, generates correct two-file structure for a "save as a glyph" prompt

### tasks

- [ ] crate scaffolding, ci, cargo workspace
- [ ] markdown-rs integration + admonition handling
- [ ] sidecar yaml loader + schema validation
- [ ] visual resolver (find `> [!visual]` blocks, look up in sidecar)
- [ ] 3 visuals: grid, callout-via-admonitions, diagram (mermaid passthrough as fallback)
- [ ] single default theme (most-of-design-budget item)
- [ ] cli: init, render, watch
- [ ] cli: `glyph visuals --schema <type>` emits the json schema for a visual (promoted from v1.0 brainstorm — reduces format errors when claude writes the sidecar)
- [ ] glyph.toml config loader with sensible defaults
- [ ] claude code skill file
- [ ] one shipped example: cloakpipe roadmap as glyph

---

## v0.2 — feature complete

**target: ~2 weeks after v0.1**
**goal: the full visual catalog, native diagram rendering, lint/squash/unsquash/extract tooling, packaging.**

success criteria:

- all five visual types (`grid`, `diagram`, `diff`, `data`, `island`) work from sidecar
- native svg diagram renderer replaces the mermaid fallback for the common cases (flow, sequence, state)
- `glyph lint` reports line-precise errors against the sidecar schema
- installable via homebrew + curl-installer in addition to cargo
- 3 published examples on github pages
- pdf output works end-to-end

### tasks

- [ ] remaining visuals: diff, data, island
- [ ] native diagram svg renderer (replaces mermaid fallback)
- [ ] `glyph lint` with line-precise errors
- [ ] `glyph squash` / `unsquash` / `extract`
- [ ] homebrew tap, install script (`curl | sh`)
- [ ] 3 example glyphs hosted on github pages
- [ ] pdf output via headless chrome

**promoted from v1.0 brainstorm:**

- [ ] **rag fix (a)** — skill requires a 1-2 sentence prose mirror near every visual marker
- [ ] **rag fix (d)** — `glyph render` emits a flattened `.txt.md` projection alongside `.html` for rag/agent ingestion
- [ ] **partial render** — `glyph render --only-visual <name> <file>.md` outputs a single visual for surgical iteration
- [ ] **diff-aware re-render** — `glyph watch` only re-renders parts that changed
- [ ] **sidecar-only edit** — `glyph patch <file> --visual <name> ...` for surgical sidecar mutation with yaml round-trip preservation

---

## v0.3 — polish

**goal: editor integration, multiple themes, broader reach (mcp, hot reload, hn launch).**

success criteria:

- vscode extension renders the glyph live in a side pane while editing
- 4 shipping themes (default, technical, slides, minimal) plus a clear path for custom themes
- reachable from any mcp client (cursor, windsurf, etc.)
- a local server with sub-second hot reload
- launched on hn

### tasks

- [ ] vscode extension with live preview pane
- [ ] custom theme support + 3 ships themes (technical, slides, minimal)
- [ ] mcp server: `glyph` tool callable from any mcp client
- [ ] `glyph serve` (local http server with hot reload)
- [ ] launch on hn

---

## post-launch (driven by usage)

these are not committed. promote based on observed user pain.

- prompt-back blocks (rendered html includes a "copy as prompt" button)
- stable section ids surviving heading renames
- multi-glyph site mode (link many glyph files into a static site like mdbook)
- math support via katex
- collaborative cursors (via crdt) for shared editing

---

## phase gating

each phase has a single make-or-break question:

| phase | gating question | if "no" |
|---|---|---|
| v0.1 | does the rendered html look good enough that you'd send it to a colleague? | stop and rebuild the theme — more code won't help |
| v0.2 | does claude reliably reach for the format on relevant prompts? | tune the skill file with more examples and a small eval harness |
| v0.3 | are people using it outside your laptop? | cut scope, focus on the one thing real users asked for |

---

## related docs

- [plan](./plan.md) — what to build first today, vertical slices
- [risks](./risks.md) — failure modes and mitigations
- [architecture](./architecture.md) — what the code looks like

---

## v1.0 — brainstorm (partially decided)

> open questions and feature ideas being weighed for v1.0 and beyond. **brainstorm only — not in the spec yet.** captured here so we don't lose the thread. as items get decided, they move into the relevant phase above and a note appears here.

### decisions log

| date | item | decision |
|---|---|---|
| 2026-05-09 | schema-emitting (`glyph visuals --schema`) | **promoted to v0.1** |
| 2026-05-09 | rag fix (a) prose mirror in skill | **committed to v0.2** |
| 2026-05-09 | rag fix (d) `.txt.md` projection from renderer | **committed to v0.2** |
| 2026-05-09 | partial render (`--only-visual`) | **committed to v0.2** |
| 2026-05-09 | diff-aware re-render in watcher | **committed to v0.2** |
| 2026-05-09 | sidecar-only edit (`glyph patch`) | **committed to v0.2** |
| 2026-05-09 | rag fix (b) embed-aware sidecar `summary:` field | open — superseded by (a)+(d) for now |
| 2026-05-09 | stable visual ids (rename-safe) | open — defer until users hit it |
| 2026-05-09 | doc graph + cross-doc context | open — v0.3 candidate |
| 2026-05-09 | test fixtures for skill stability | open — v0.3 candidate |
| 2026-05-09 | bidirectional html → glyph extraction | open — v0.3 candidate |
| 2026-05-09 | interactive island library | open — post-launch experiment |
| 2026-05-09 | provenance tracking | open — post-launch experiment |

### the rag question

a real concern surfaced: most rag pipelines ingest plain `.md` files. what does an embedder see when it eats a glyph file?

three scenarios, each a real pipeline:

1. **embedder ingests `roadmap.md` only (no sidecar)** — the prose is intact. callouts are intact (admonitions are just blockquotes with `[!risk]` syntax — embedders see them as text). but visual references are now `> [!visual] go-to-market-comparison` — a literal string. when someone asks "what's the rejected go-to-market option?" the rag retriever returns prose chunks that say "we considered three approaches" but the actual three approaches are in the yaml. **retrieval fails.** this is the default scenario for almost every rag pipeline that scrapes markdown files.
2. **embedder ingests both `.md` and `.glyph.yaml`** — works in theory. but most rag pipelines don't know about sidecars. realistic for power users with a custom loader, not for "i pointed llamaindex at my docs folder."
3. **embedder ingests the rendered `.html`** — worse than markdown. html-to-text strips structure and adds noise. svg becomes nothing useful.

so glyph as currently designed is rag-hostile by default. that's a real problem.

#### fixes, ranked

**a. prose mirror in the markdown.** when claude writes a visual to the sidecar, it also writes a 1-2 sentence textual summary in the prose right next to the marker:

```markdown
we considered three approaches.

> [!visual] go-to-market-comparison

the three approaches: direct enterprise sales (rejected — long cycles),
b2b2b through ai companies (selected — they own regulated-industry
relationships), and pure oss-only (rejected — no revenue path).
```

prose is rag-ingestible. rendered html still has the chart. tiny deliberate redundancy. claude is naturally inclined to do this anyway when explaining things — the skill makes it required.

- **cost**: ~50 extra prose tokens per visual.
- **fix**: full. rag works on the markdown alone. github readers benefit too.

**b. `glyph render` emits a `.rag.md` artifact alongside the html.**

a second render path that targets text instead of visual fidelity. grids become bulleted lists, diagrams become "X connects to Y via Z" sentences, diffs become before/after blocks. you point your rag pipeline at `*.rag.md` files. the source `.md` stays clean.

- **cost**: a second rendering path to maintain — but small, just text templates per visual type.
- **fix**: full. rag pipelines work on a known-good text format with no missing context.

**c. embed-aware sidecar.** the yaml has an optional `summary:` per visual. when missing, the renderer auto-generates one (worse quality). when present, the rag artifact uses it. best of both.

**d. "two artifacts for two consumers" framing.**

every glyph doc has, intrinsically, two audiences: a visual reader (human in chrome) and a text reader (rag, search, agent ingesting later). build for both as first-class. `glyph render` emits:

```
roadmap.html       ← visual reader (chrome, share)
roadmap.txt.md     ← text reader (rag, agent ingestion, search, accessibility)
```

the source `.md` stays the editable source of truth. the two outputs are deterministic projections.

this turns rag from a worry into a feature. **"glyph docs are rag-native by design — every doc ships with a flattened text projection that captures all the structured visual content as prose."** sales point.

**leaning toward**: combine **(a) + (d)** — prose mirror requirement in the skill, plus a `.txt.md` rag projection from the renderer.

---

### agent-optimization features (brainstorm)

stepping back from rag. what other features would make glyph genuinely better for agents — optimized output, fewer tokens, more efficient, faster?

ordered by how much each one earns its complexity.

#### tier 1 — high-value, low-cost

- **stable visual ids** — visual content keyed by stable hash; the human-readable name in the marker can change without the linkage breaking. claude renames freely without coordinating two files.
- **partial render mode** — `glyph render --only-visual go-to-market-comparison roadmap.md` outputs just one visual. lets claude verify a single change without re-rendering the whole doc. saves tokens in agentic loops where claude iterates on a chart.
- **diff-aware re-render** — `glyph watch` only re-renders parts that changed. a 50-line prose edit doesn't redraw 6 unchanged diagrams. fast feedback loop matters when claude is iterating.
- **schema-emitting** — `glyph visuals --schema grid` emits the full json schema for a visual. claude ingests this into its context to know exactly what fields are valid. small (~100 tokens per type). enables strict validation; reduces "claude wrote `cards:` when the field is `items:`" errors.
- **sidecar-only edit mode** — `glyph patch roadmap --visual go-to-market-comparison --add-card '{...}'` lets claude make surgical edits to the sidecar without re-emitting the whole yaml. yaml round-tripping preserves comments + ordering. unsexy infrastructure that makes claude reliable on long-lived docs.

#### tier 2 — medium-value, medium-cost

- **doc graph** — every glyph doc declares connections (see-also, extends, supersedes) in frontmatter. `glyph graph` produces a navigable graph of all docs. claude reading any single doc can pull in declared neighbors automatically. solves "i gave claude this 500-line spec but it needs context from 3 other docs" at the filesystem level.
- **versioned docs** — every render produces a content hash. `glyph diff roadmap@v1 roadmap@v2` shows semantic (not textual) changes. useful for review workflows.
- **test fixtures for the skill** — ship a small eval set of `user prompt → expected glyph output structure` examples. `glyph test-skill` runs a fresh claude and checks if it correctly reaches for visuals. nobody does this for skills and it's the actual blocker on adoption.
- **doc-level token budget** — `glyph render --check-tokens 8000 roadmap.md` flags if rendered or source exceeds a threshold. useful when docs are fed back to claude (rag, agent context). bundle-size check for agent docs.
- **streaming render** — for large docs, `glyph render --stream` emits html progressively. polish, but matters for "i'm iterating fast on a long spec."

#### tier 3 — speculative but interesting

- **bidirectional html → glyph** — `glyph extract --from-html artifact.html` recovers a `.md` + `.glyph.yaml` pair. reversible. lets users migrate from "claude is just writing html" to "claude is writing glyph" without rewriting.
- **collaborative editing via crdt** — multiple agents (or agent + human) editing concurrently. probably overkill for v1 but interesting as docs become shared workspace artifacts in multi-agent setups.
- **embeddable visual widgets** — every visual gets a stable embed url. drop a single grid or diagram into any other doc, slack message, github issue by reference. visuals as reusable assets, not one-off renders.
- **agent-driven theme generation** — `glyph theme generate --from-screenshot brand.png` produces a custom theme from a brand reference. probably v3, strong differentiator.
- **interactive island library** — instead of every island being a hand-written html file, ship a library of common island templates (slider, prompt-back button, draggable list, threshold tuner) parameterized by yaml. claude picks a template and configures it via the sidecar. closes the gap between "structured visuals" (cheap, constrained) and "raw html islands" (powerful, expensive).
- **provenance tracking** — every visual in the sidecar carries a `from:` field referencing the prompt/data that produced it. trace "where did this number come from?" useful for review, reproducibility, audit. natural fit for regulated-industry use cases.

#### tier 4 — ideas to cut

- **custom directive plugins** — real demand ~3 people; complexity cost high. cut.
- **multi-format output (docx, latex)** — pdf is enough. pandoc exists.
- **real-time collaboration server** — kills the local-first ethos.
- **ai-powered "improve this section" button in rendered html** — creep into being a writing tool. glyph is plumbing, not wysiwyg.

---

### honest sequencing take

if these brainstorm items get committed, here's how they'd slot in:

**v0.1 must-haves to add beyond what we sketched** (cheap, high-leverage):

- prose mirror requirement in the skill (rag fix **a**) — basically free, makes rag work
- `--rag` output mode that emits the flattened `.txt.md` projection (rag fix **d**) — small additional renderer, big positioning win
- schema-emitting (`glyph visuals --schema`) — small, makes claude more reliable

**v0.2 wins**:

- partial render mode
- diff-aware re-render
- schema validation in `glyph lint` with line-precise errors
- sidecar-only edit mode (`glyph patch`)

**v0.3 differentiators**:

- doc graph for cross-doc context
- test fixtures for skill stability
- bidirectional html → glyph extraction

**post-launch experiments**:

- interactive island library (where it gets fun)
- provenance tracking (regulated-industry angle, ties to cloakpipe muscle)

---

### the framing that emerges

with these added, glyph isn't "markdown plus visuals." it's a format **optimized for the agent loop specifically.** every feature targets a specific failure mode of "claude generates a doc, edits it 5 times, you read it, you share it, someone else's agent later ingests it."

the visual richness story is the surface pitch. the deeper story: **docs that survive the full agent-human-agent lifecycle without losing context, breaking on edits, or becoming unreadable.**

stronger positioning than "markdown but with svgs." also genuinely new — nobody is building format infrastructure for the agent loop. mdx, markdoc, asciidoc all assume humans write the content.

candidates that feel like defining features rather than nice-to-haves: **interactive island library** and **test fixtures for skill stability**. worth pushing harder on.

---

> **status**: brainstorm. nothing here is committed to the spec yet. when an item is approved, it moves out of this section into the relevant phase above and into [spec.md](./spec.md).

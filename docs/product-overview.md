# product overview

> turn the docs your agent writes into something worth reading

---

## what glyph is

glyph is a small rust cli + claude code skill that does two things:

1. **renders any plain markdown file to a polished, self-contained html file** that opens in any browser, prints cleanly to pdf, and looks good without you touching css.
2. **adds a structured "visuals" sidecar** for the cases where prose alone isn't enough — diagrams, comparison grids, callouts, interactive widgets. visuals live in a separate `.glyph.yaml` file. the markdown source stays pure markdown.

the source files stay readable. the rendered html is shareable. claude can edit prose and visuals independently without breaking either. configurable via a project-level `glyph.toml`.

---

## the problem

agents now write the docs. humans review them. markdown was designed for humans writing for humans — when one end becomes an agent, the equilibrium breaks:

- claude writes 500-line markdown specs. nobody reads past line 100.
- claude tries to draw architecture diagrams in ascii. they look terrible.
- claude can't render colors, interactive sliders, side-by-side comparisons inline.
- you can't easily share `.md` files — browsers don't render them, slack mangles them.

a competing argument (trq212 / claude code team) says: ship full html artifacts directly. that solves the rendering problem but introduces new ones — 2-4x slower generation, noisy diffs, harder incremental edits by claude, and 5-10x more tokens for equivalent richness.

**glyph's bet**: keep the markdown source pure, push structured visual data to a sidecar, and ship a renderer that produces an html artifact as good as the hand-written kind — at a fraction of the tokens.

---

## who this is for

**primary**: developers using claude code who generate specs, plans, pr explainers, research summaries, or strategy docs frequently and want them readable and shareable.

**secondary**: anyone with plain markdown they want rendered to a polished standalone html file without setting up a static site generator.

**not for**: blog posts, books, or anything where github's native markdown render is already the right answer.

---

## what success looks like

- a developer writes "save as a glyph" in claude code. claude produces a `.md` + `.glyph.yaml`, renders it, hands them an `.html` file. they open it in chrome and it looks good enough to send to a stakeholder without further editing.
- the same `.md` file, opened on github, still reads cleanly — visuals degrade to "visual: name" hints in styled callouts.
- editing the doc later (prose changes vs. visual changes) touches one file, not both. claude doesn't break adjacent structure.
- the rendered html is one file, ~50-150kb, fully self-contained, mobile-responsive, prints to pdf cleanly via `cmd+p`.

---

## why ship this

- solves a real problem rohan hits weekly (long claude-generated specs nobody reads).
- fits the cloakpipe / primd / clipd / workz pattern — small daemon-shaped tool, single binary, oss.
- shows up well on hn and developer twitter.
- natural follow-on to claude code mumbai presence and the broader skills ecosystem.
- if it works, it's a useful tool for hundreds of devs immediately.
- if it doesn't take over the world, it's still a 1-week investment in a personal tool that improves your own workflow.

---

## token economics — why the sidecar wins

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

## related docs

- [architecture](./architecture.md) — how glyph is built (crates, pipeline, stack)
- [visual-spec](./visual-spec.md) — the sidecar format and visual catalog
- [phases](./phases.md) — what ships when
- [plan](./plan.md) — what to build first today
- [risks](./risks.md) — what could kill this

# risks

> what could kill this, ranked by severity, with mitigations.

---

## r1 — default theme looks ai-slop

**severity: critical (unfixable failure mode if not handled)**

if the rendered html doesn't visibly out-class github's native render, the entire pitch collapses. the product *is* the artifact; if the artifact looks generic, glyph has no reason to exist.

**mitigation:**

- spend **30%+ of v0.1 build time on the default theme.** not after the code — alongside it.
- lock the theme decisions early: font stack, max-widths, callout colors, code-block style, sticky toc, print css.
- get external eyes on rendered samples before launch (vaibhav, claude code mumbai friends).
- **gating question for v0.1**: would you send the rendered html to a stakeholder without further editing? if no, stop and rebuild the theme.

---

## r2 — claude doesn't reach for the format consistently

**severity: high**

the skill file is the make-or-break component. if claude generates plain markdown when a glyph would have served better — or worse, generates a glyph for a one-paragraph note — the workflow stays broken even with great rendering.

**mitigation:**

- ship v0.1 with thorough skill examples covering 5-10 representative prompts.
- build a small eval harness: run claude code against reference prompts, manually grade the output structure.
- iterate the skill file until it hits the right structure on at least 4 of 5 reference prompts.
- expose `prefer_markdown_over_visuals` config so users can tune per-project.
- track real-world usage (anonymized): which docs are getting 6+ visuals? overgeneration is a tuning signal.

---

## r3 — adoption inertia ("yet another markdown variant")

**severity: high**

projects that look like format-wars die. the bar to adopt a new doc format is enormous; users have to learn syntax, retrain their tools, and trust the format won't churn.

**mitigation:**

- **positioning is "claude code workflow tool" + "polished markdown renderer," not "format."** users see `.md` files and `.html` outputs; the sidecar is invisible if they don't have visuals.
- the entry-level use case is `glyph render foo.md` on a folder of plain markdown notes, no directives required.
- the "format" is just commonmark + admonitions. zero foreign syntax in the prose source.
- ship `glyph squash` / `unsquash` so single-file mode is one command away.
- target distribution channels where the audience already exists: hn, claude code mumbai, dev twitter.

---

## r4 — diagram quality

**severity: medium**

native svg generation (force-directed flow layout, sequential sequence, graph-walk state) is the technically hardest part of the v0.2 scope. if diagrams look bad, the `diagram` visual type becomes a liability and people stop using it.

**mitigation:**

- **ship v0.1 with mermaid passthrough.** mermaid is battle-tested. acceptable for v0.1; replace later.
- replace with custom layouts in v0.2 only after the workflow itself is validated.
- for layouts that don't fit a standard pattern, allow `> [!visual] name` to point at a `mermaid` body in the sidecar as an explicit escape hatch.

---

## r5 — sidecar drift (prose mentions a visual that doesn't exist, or vice versa)

**severity: medium**

claude editing prose vs. sidecar independently is the design's strength. but it also means the two files can disagree: prose references a visual name that's missing from the sidecar, or the sidecar has stale visuals.

**mitigation:**

- `glyph lint` validates the cross-references and reports line-precise errors.
- the renderer fails loudly on missing visuals (with the source location quoted).
- the skill file teaches claude to keep names consistent on cross-cutting renames.
- post-v1: a "garbage-collect unused sidecar entries" sub-command.

---

## r6 — island sandboxing escapes

**severity: medium (security-flavored)**

islands are escape-hatch html. a malicious or sloppy island could break out of its scoped css, exfiltrate data, or render badly when shared.

**mitigation:**

- wrap islands in a same-origin iframe stub with strict csp.
- scope all island css using a unique class prefix per island.
- document islands as "use sparingly" in the skill file and the visual-spec docs.
- defer islands to v0.2 — no need to ship v0.1 with them.

---

## r7 — single-binary distribution limits

**severity: low**

shipping headless chrome for pdf rendering breaks the "single static binary" promise. mermaid-cli is also a node dependency.

**mitigation:**

- pdf is opt-in (`also_produce = ["pdf"]` in config). if chrome isn't available, glyph errors clearly and tells the user how to install it.
- mermaid is the v0.1 fallback; v0.2 replaces it with native rust svg layout, removing the node dep.
- publish the binary via cargo, homebrew, and `curl | sh` separately. each channel handles its dep set.

---

## r8 — theme customization complexity

**severity: low (post-v1)**

once users want their own themes, the support surface explodes — color tokens, font choices, layout primitives, dark mode, accessibility.

**mitigation:**

- v0.1: one theme, no customization.
- v0.2: ship 3 named themes (default, technical, slides, minimal) but no custom-theme api.
- v0.3: open a theme api with explicit, documented hook points. resist scope creep.

---

## r9 — performance regression on large docs

**severity: low**

target: <100ms for a 500-line doc with 6 visuals. if user docs grow to 5000 lines or 50 visuals, render time can balloon.

**mitigation:**

- benchmark in ci against fixed inputs.
- cache rendered visuals by sidecar-content hash.
- mermaid passthrough is the most likely bottleneck — measure first, fix if needed.

---

## risk gating per phase

| phase | top 3 risks to actively manage |
|---|---|
| v0.1 | r1 (theme), r2 (skill), r4 (diagrams via mermaid) |
| v0.2 | r2 (skill in real use), r4 (native diagrams), r5 (lint surfaces drift) |
| v0.3 | r3 (adoption / launch), r6 (islands), r8 (theme customization) |

---

## related docs

- [phases](./phases.md) — what ships when
- [plan](./plan.md) — what to build first
- [product-overview](./product-overview.md) — why this is worth shipping despite the risks

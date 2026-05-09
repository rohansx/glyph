# glyph — docs

> turn the docs your agent writes into something worth reading.

a small rust cli + claude code skill that renders plain markdown to polished, self-contained html — with a structured "visuals" sidecar for the cases where prose alone isn't enough.

---

## start here

| if you want to... | read |
|---|---|
| understand what glyph is and why it exists | [product-overview](./product-overview.md) |
| see how it's built (crates, pipeline, stack) | [architecture](./architecture.md) |
| know what ships in each version | [phases](./phases.md) |
| start building today | [plan](./plan.md) |
| understand the sidecar format and visual types | [visual-spec](./visual-spec.md) |
| know what could go wrong | [risks](./risks.md) |
| read the original spec verbatim | [spec](./spec.md) |

---

## the doc set at a glance

- **[product-overview.md](./product-overview.md)** — what glyph is, the problem, the audience, why ship it. token economics + graceful degradation table.
- **[architecture.md](./architecture.md)** — two-surface design, crate layout, rendering pipeline, stack choices, cli surface, `glyph.toml` config reference.
- **[phases.md](./phases.md)** — v0.1 / v0.2 / v0.3 / post-launch with checkboxes and gating questions.
- **[plan.md](./plan.md)** — opinionated shipping order. vertical slices, day by day, with the rule "what to build first today."
- **[visual-spec.md](./visual-spec.md)** — the sidecar format, every visual type's schema, the decision tree for "use a visual or use prose," and the claude code skill file.
- **[risks.md](./risks.md)** — failure modes ranked by severity, each with a mitigation. risk gating per phase.
- **[spec.md](./spec.md)** — the original spec, preserved verbatim as the source of truth.

---

## reading order for a new contributor

1. [product-overview](./product-overview.md) — get the why
2. [architecture](./architecture.md) — get the how
3. [visual-spec](./visual-spec.md) — get the schema
4. [plan](./plan.md) — get the next ten things to do
5. [phases](./phases.md) + [risks](./risks.md) — keep open as you work

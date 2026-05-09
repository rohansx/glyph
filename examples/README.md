# examples

> hand-written glyph fixtures used to validate the format and to exercise every visual type. these are the input side of golden-snapshot tests for the renderer.

---

## files

| pair | what it exercises |
|---|---|
| `cloakpipe-roadmap.{md,glyph.yaml}` | marquee example. grid + flow diagram + state diagram + admonition callouts (note/warning/risk). long-form prose. multiple sections. frontmatter. |
| `pr-explainer.{md,glyph.yaml}` | small focused doc. diff visual (rust code) + sequence diagram. checklist markdown. minimal layout. |
| `architecture-review.{md,glyph.yaml}` | meta example. flow diagram + grid + data table. technical theme. demonstrates visual-named-after-content style. |

---

## coverage matrix

| visual type | example file |
|---|---|
| `grid` | cloakpipe-roadmap, architecture-review |
| `diagram` (flow) | cloakpipe-roadmap, architecture-review |
| `diagram` (sequence) | pr-explainer |
| `diagram` (state) | cloakpipe-roadmap |
| `diff` | pr-explainer |
| `data` | architecture-review |
| `island` | _(none yet — add when v0.2 lands)_ |
| admonitions: note / warning / risk / tip | cloakpipe-roadmap, pr-explainer, architecture-review |
| frontmatter overrides | all three |
| layout: `doc` | cloakpipe-roadmap, architecture-review |
| layout: `minimal` | pr-explainer |
| theme: `default` | cloakpipe-roadmap |
| theme: `technical` | architecture-review |

---

## how these are used

- **as design-validation**: they force us to write real glyphs by hand before the renderer exists. if a fixture feels awkward to write, the format is wrong.
- **as renderer input**: once `glyph render` exists, these are the canonical inputs. expected outputs (rendered html) are committed alongside as snapshot fixtures.
- **as documentation**: the cloakpipe-roadmap is shipped on the readme as the "what does a glyph look like?" answer.
- **as the skill eval set**: a separate task ("write a roadmap for X" / "explain pr Y") should produce a glyph that's structurally close to these. used to grade the claude code skill.

---

## conventions

- file naming: `<topic>.md` and `<topic>.glyph.yaml` — same stem, sidecar suffix.
- visual names in yaml: kebab-case, descriptive (`go-to-market-comparison`, not `chart-1`).
- each `> [!visual] name` reference in prose has a matching key in the sidecar. unresolved references should fail `glyph lint`.
- prose around a visual reference should give enough context that the doc reads sensibly even if the visual fails to render.

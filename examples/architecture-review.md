---
title: architecture review — glyph rendering pipeline
date: 2026-05-09
author: rohan
glyph:
  theme: technical
  layout: doc
---

# architecture review: glyph rendering pipeline

## context

we need to pick the rendering pipeline shape for `glyph render`. the choice constrains how visuals plug in, how the watcher invalidates work, and how a future mcp server hands chunks to other tools. picking wrong now means rewriting `glyph-core` and `glyph-render` later.

## current proposal

walk the markdown ast in a single pass, resolving visual references against the loaded sidecar, and emit one self-contained html file at the end.

> [!visual] proposed-pipeline

each stage has one responsibility and a clean input/output type. the stages can be split across crates without circular dependencies.

## alternatives considered

> [!visual] pipeline-alternatives

the multi-pass approach was tempting because it's easier to reason about each stage in isolation, but it doubles the parse cost and we haven't observed a real need yet. the streaming approach would be required only if we shipped large-doc support (>10k lines) in v1.

## perf budget

target: <100ms render for a 500-line doc with 6 visuals. budget split:

> [!visual] perf-budget

theme injection is constant cost regardless of doc size. parsing scales with doc length but is cheap. visual rendering scales with the number of visuals and their type (mermaid is the slow one).

## decision

go with the **single-pass** proposal. revisit only if:

1. profile shows resolver/renderer becoming the hot path (>40% of total time)
2. real users hit doc sizes that make full re-renders unacceptable (>2s)

> [!note]
> single-pass with explicit stage boundaries gives us the option to break it into multiple passes later. moving from single-pass to multi-pass is a refactor; moving from multi-pass to streaming is a rewrite.

## open questions

- should the visual resolver fail fast on a missing sidecar entry, or render a placeholder and warn? leaning toward fail-fast for v0.1, downgrade to warning post-launch if users complain.
- where does mermaid passthrough error handling sit — the component renderer, or the orchestrator? leaning toward the component (own its own error surface).
- island sandboxing pass — does it run before or after theme injection? probably before, so theme styles can target island wrappers.

## next steps

- [ ] write the stage trait + concrete impls (week 1)
- [ ] benchmark scaffolding so we catch perf regressions (week 1)
- [ ] revisit alternatives at end of v0.1 if budget is exceeded

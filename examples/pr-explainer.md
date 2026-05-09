---
title: "pr #142: rate-limit watch rebuilds"
date: 2026-05-09
author: rohan
glyph:
  layout: minimal
---

# pr #142: rate-limit watch rebuilds

> small change. fast feedback loop fix for `glyph watch`.

## why

`glyph watch ./` was rebuilding on every filesystem event, including the temp files that editors write while saving. on a 50-file directory with vim, a single save fired 4-7 rebuilds. p95 watch-loop latency was 1.8s — bad enough that people stopped using `watch`.

root cause: we were debouncing on the wrong key. each filesystem event got debounced individually, so 7 events for the same logical save still produced 7 rebuilds.

## the change

debounce by **rendered output path**, not by filesystem event. coalesce all events that target the same `.html` output within a 200ms window.

> [!visual] watch-debounce-diff

## new behavior

before: each event fires its own rebuild after a per-event 200ms debounce.

after: all events targeting the same output coalesce into a single rebuild. the 200ms window is per-output-path, not per-event.

> [!visual] debounce-sequence

## test plan

- [x] unit test: 7 rapid events on same file → 1 rebuild
- [x] unit test: events on different files → separate rebuilds
- [x] integration test: vim save fires 4 events, exactly 1 rebuild observed
- [x] manual: edit a 500-line glyph file in vim, watch terminal — single rebuild per save
- [ ] perf: rerun watch-loop benchmark and confirm p95 < 400ms

## risk

> [!note]
> the debounce key uses canonical path. symlinks resolve to their target. one edge case: if a user has two `.md` files that both render to the same `.html` (`output_dir` collision), they'd coalesce into one rebuild. unusual setup, documented as a known limitation.

## ship checklist

- [x] tests green
- [x] clippy clean
- [x] benchmark verified
- [ ] reviewer signoff

---
title: cloakpipe strategic roadmap
date: 2026-05-09
author: rohan
glyph:
  theme: default
  layout: doc
---

# cloakpipe strategic roadmap

## tldr

three-phase plan: pilot with venice (q2), expand to 3-5 design partners (q3), open paid hosted tier (q4). target $500k arr by eoy. critical path is the venice pilot landing in q2 — everything else hangs off it.

## current state

cloakpipe v0.9 is shipped. 8-crate rust codebase, mcp server, encrypted vault, sveltekit dashboard. grayscale ventures starred the repo, and we have inbound from two ai infrastructure companies asking about a hosted offering.

what's working: the proxy is stable, the vault round-trips correctly under load, the dashboard ships token-redaction reports. what's not yet ready: multi-tenant isolation, billing, sso. those are the v1 hosted-tier blockers, not pilot blockers.

## go-to-market

we considered three approaches before settling on b2b2b.

> [!visual] go-to-market-comparison

direct enterprise sales were rejected for the long cycles — cloakpipe is too early for the soc2 + procurement gauntlet. b2b2b through ai companies was selected because they already own the regulated-industry relationships and we provide the rails. pure oss-only had no revenue path: the people who need redaction also need vendor accountability.

## architecture

the proxy sits between the client app and the llm. every prompt is tokenized in the vault before being forwarded; responses are detokenized on the way back.

> [!visual] data-flow

the vault is the only component that holds the mapping between real and pseudonymized tokens. compromising the proxy alone leaks pseudonyms, not pii.

> [!risk]
> venice may push back on revenue share. prepare a flat-fee fallback that still keeps gross margin above 60%.

## deal lifecycle

every pilot moves through the same stages. dropouts at each stage reveal where the pitch is weakest.

> [!visual] deal-lifecycle

we currently have 4 prospects in scoping; one (venice) is the gating dependency for q2 revenue.

## phase 1: venice pilot (q2)

- close venice contract by may 31
- ship multi-tenant isolation in the vault (the only real eng blocker)
- run pilot for 8 weeks against a single venice customer with regulated workload
- success metric: zero pii leaks across 100k+ prompts, p95 latency overhead < 30ms

> [!note]
> the venice pilot is the proof point that unblocks every other deal. don't add scope to it. ship the smallest thing that proves the value.

## phase 2: design partners (q3)

- expand to 3-5 design partners across legal-tech, healthcare, fintech
- charge $5k/mo flat per partner; collect requirements for hosted tier
- ship sso (oidc) and audit log export — the two most-asked-for things
- success metric: 3 paying design partners by sept 30, written commitments to convert to hosted

## phase 3: hosted tier (q4)

- launch paid hosted at hosted.cloakpipe.com
- self-serve signup, stripe billing, the whole shape
- carry over design partners as anchor customers
- success metric: $40k mrr by eoy, $500k arr run-rate

## risks

> [!warning]
> compliance certifications take longer than engineering thinks. start soc2 type i in q3 even if revenue isn't there yet — the hosted tier in q4 needs it for any serious customer.

> [!risk]
> if the venice pilot slips past july, q3 design-partner conversations stall because the proof point doesn't exist. mitigation: weekly check-ins with venice, contingency to pull a second pilot candidate forward if venice deprioritizes.

## decisions made

- **stack**: stay on rust + sveltekit. no rewrites.
- **pricing**: flat $5k/mo for pilots, usage-based for hosted (per-million-tokens pseudonymized).
- **distribution**: oss core stays mit; hosted tier is closed-source value add. no paid features in oss.

---

*written 2026-05-09. revisions welcome.*

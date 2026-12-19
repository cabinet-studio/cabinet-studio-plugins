---
name: lnc-controller
description: Use when answering what the Advantech-LNC milling controller supports (G/M codes, parameters, alarms, canned cycles, compensation, coordinate systems), or when grounding LNC post-processor and verifier work in programming-manual evidence.
---

# LNC Controller Reference

`docs/lnc-cnc-knowledge/` is the structured extraction of the Advantech-LNC Milling Programming Manual V01.02.000 (2016/05, id 4408230009): 63 G-codes, 11 M-codes, 29 parameters, 7 alarms, 13 canned cycles, 17 modal groups, 31 state transitions, 42 validation rules. It documents the controller family, not the target machine. It is evidence for, not a replacement of, the ADR 0003 target packet.

## When to use

- Answer "does LNC support X" for any G/M word, parameter, alarm, or cycle.
- Ground a post-processor or verifier change in manual evidence with page citations.
- Decide whether a behavior is controller-defined or builder/machine-dependent.
- Find exact syntax, modal group, cancel conditions, or movement sequences.

Do not use this for emitting programs; use the `lnc-gcode` skill. Do not use this for machine setup, workholding, or operation-manual questions; use `docs/lnc-woodworking-knowledge/`.

## Quick reference

| Question | Answer location |
| --- | --- |
| All G-codes, one section each | `documentation/03-g-code-reference.md`, `data/g-codes.json` |
| All M-codes + LADDER dependence | `documentation/04-m-code-reference.md`, `data/m-codes.json` |
| Modal groups + defaults | `data/modal-groups.json`, `documentation/06-controller-state-model.md` |
| Cycle movement sequences | `documentation/10-machining-cycles.md`, `data/machining-cycles.json` |
| Compensation corner matrix | `documentation/09-tool-compensation.md` |
| Parameters / alarms | `documentation/12-*.md`, `documentation/13-*.md`, `data/*.json` |
| Validation rules (42) | `data/validation-rules.json`, `documentation/15-*.md` |
| Manual contradictions | `documentation/18-documentation-discrepancies.md` |
| Unknowns + missing docs | `documentation/19-knowledge-gaps.md` |
| Verbatim programs | `examples/source-examples/*.nc` (UNVERIFIED proposed patterns in `proposed-examples/`) |

Lookups (run from repo root):

```sh
jq '.[] | select(.id=="G73")' docs/lnc-cnc-knowledge/data/g-codes.json
jq '.[] | select(.dependence!="general_cnc") | .id' docs/lnc-cnc-knowledge/data/m-codes.json
jq '[.[] | select(.source.evidence=="ambiguous") | .id] | unique' docs/lnc-cnc-knowledge/data/*.json
```

Page map: `pdf_page = printed_page + 4`. Every record carries `source { printed_page, pdf_page, section, evidence }`.

## Invariants

- Precedence is target packet > KB > general CNC knowledge. A KB `documented` fact still needs packet confirmation (firmware, PLC revision, live parameter values) before emission.
- Evidence classes are load-bearing: `documented`, `derived`, `recommended`, `machine_dependent`, `ambiguous`, `unknown`. `null` means unknown; never fill it from Fanuc habit.
- The manual has no G20: inch mode is `unknown`, and the post is metric-only (G21).
- M00/M01/M02/M30/M98/M99 are general CNC functions. M03/M04/M05/M08/M09 are factory-standard LADDER and `machine_dependent`; M08 is additionally never emitted by the current recipe.
- Three parameter conflicts are unresolved: cancel Type A/B `0131` (verbatim, breaks the 5xxxx series), G31 feed `170000-vs-160000`, G76/G87 shift `170003-vs-160010`. Never hard-code any of them.
- G87 forces G98; G99 with G87 is prohibited (interference).
- Compensation entry and G40 cancel blocks must be G00/G01, never arcs; entry Type A/B is parameter 50060.
- Mirroring flips cut-side sense; the manual's "compensation remains valid under mirror" states no G41/G42 swap rule.
- No T-word, tool-change M-code, travel limits, or S-word semantics in this manual; those live in the operation manual and target packet.

## Proof

```sh
jq -e '. | length == 63' docs/lnc-cnc-knowledge/data/g-codes.json
jq -e '[.[] | select(.source == null)] | length == 0' docs/lnc-cnc-knowledge/data/g-codes.json
jq -r '.[] | select(.pdf_page == 180) | .status' docs/lnc-cnc-knowledge/sources/page-coverage.json
```

Expected: `true`, `true`, and a non-`missing` status (coverage is 180/180).

## Common mistakes

- Treating the KB as the target packet: it pins no firmware, PLC revision, or live values.
- Assuming Fanuc defaults (G20, M08 plumbing, R-sign arcs, G41/G42 swap under mirror) apply to LNC.
- Emitting verbatim manual examples or `proposed-examples/` as production programs; all are UNVERIFIED.
- Citing a page number without saying whether it is printed or PDF.

---
name: lnc-machine-profile
description: Use when modeling LNC MW woodworking controller or machine capabilities in cabinet-studio-cnc — series differences (MW2200/MW2800/MW2900/MW5800), user/system parameters, hardware subsystems, machine-profile schema, or commissioning data design.
---

# LNC Machine Profile

## Core principle

Controller ≠ machine. Two machines on the same LNC MW series differ in tool
magazines, drilling banks, M-code assignments, vacuum zones, and axis setup.
`docs/lnc-woodworking-knowledge/profiles/mw*.template.json` are **controller
capability templates** (`verified: false`) — never a shippable machine profile.
A verified machine profile additionally needs a parameter backup, PLC mappings,
firmware revision, NC samples, and physical geometry, none of which the manual
supplies. See `documentation/22-machine-capability-model.md`.

For emitting NC, use `lnc-woodworking-post` instead; this skill is the modeling
reference behind it.

## Series at a glance

| Series | Panel | Notes |
|---|---|---|
| MW2200 | Software panel: main (A) + mode (B) + operating (C) areas | F1–F12 customizable, 6 fixed buttons (vacuum, positioning, changer ±, spindle start/stop) |
| MW2800/MW2900 | Same series; +1 manufacturer-customized operation screen, keyboard/mouse | No resident software panel (2800); MW2900 differences are manufacturer-defined |
| MW5800 | Standard screen, identical to MW2200 main area | Same button positions as MW2200 |

Full comparison: `documentation/02-controller-series.md`,
`data/controller-models.json`, `data/controller-capabilities.json`.

## Lookup map

| Need | File |
|---|---|
| Capability model + what the manual lacks | `documentation/22-machine-capability-model.md`, `data/knowledge-gaps.json` |
| Series/panel/HMI reference | `documentation/02-controller-series.md`, `04-controller-interface.md` |
| Operation modes + state model (MEM/MDI/MPG/JOG/INC.JOG/ZRN/MPG DRY/SBK) | `documentation/03-operation-modes.md`, `05-operational-state-model.md`, `data/operational-modes.json`, `data/operational-states.json`, `data/state-transitions.json` |
| User parameters (8000.x bits … 94xx M-code refs, R1181393/R1181401) | `documentation/15-machine-parameters.md`, `data/user-parameters.json` (113 entries) |
| System parameters (9 categories, §5.2) | `data/system-parameters.json` |
| Hardware subsystems + spindle model | `data/hardware-subsystems.json`, `data/spindle-capabilities.json`, `documentation/07-spindle-system.md` |
| PLC signals + IO mapping paths | `data/plc-signals.json`, `data/io-mappings.json`, `documentation/16-plc-and-io.md` |
| Schemas for profile/capability/parameter/subsystem/rule | `schemas/*.schema.json` |
| Controller templates (NOT machine profiles) | `profiles/mw2200|2800|2900|5800.template.json` |
| Manual ambiguities (carousel vs bamboo-hat, shared params, typos) | `documentation/25-documentation-discrepancies.md` |
| Milling-manual cross-reference | `documentation/27-programming-manual-cross-reference.md` |

Sibling pack `docs/lnc-cnc-knowledge/` covers the milling programming manual
(G-code language) — cite it for language semantics, never for MW hardware facts.

## Evidence rules

Every `data/*.json` record carries
`source{document, version, printed_page, pdf_page, section, evidence}` with
`pdf_page = printed_page + 1` (pdf 1–3 are cover/contents).
`documented_default` = manual default, `observed_example` = one screenshot's
values (never defaults), `machine_dependent`/`unknown` = must come from
commissioning. Use `null`, never a guess, for unlisted specs (max RPM, drill
geometry, kerf, PLC addresses, axis config).

## Common mistakes

- Shipping a `profiles/mw*.template.json` as a machine profile.
- Seeding screenshot values (T.NUM=12, 8053=2, 8332=2810000) as defaults.
- Assuming a controller-supported function is installed on every machine.
- Assuming logical tool ID = magazine slot (see `data/tool-number-conventions.json`).
- Inferring drill-bank geometry from T21–T61 numbering alone.

## Example

"Does the MW2800 support double-station dust removal?" →
`data/controller-capabilities.json` + `documentation/14-dust-removal.md`:
the controller function exists (§4.5.2, params 8324–8330/8336), but stations,
cylinders, and coordinates are per-machine — answer "controller-capable,
machine-dependent", and require commissioning data before code claims support.

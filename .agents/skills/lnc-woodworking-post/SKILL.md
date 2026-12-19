---
name: lnc-woodworking-post
description: Use when generating, modifying, or verifying NC output for LNC MW woodworking controllers (MW2200/MW2800/MW2900/MW5800) in cabinet-studio-cnc — M-code selection, spindle/vacuum/positioning emission, tool numbering, or post-recipe and verifier changes.
---

# LNC Woodworking Post

## Core principle

`docs/lnc-woodworking-knowledge/` holds **documented defaults**, not machine truth.
Every woodworking M-code except M15/M16/M17 is user-configurable on the
controller's M-code setting page. The post recipe (`crates/cnc-core/src/post/lnc.rs`)
today emits only fixed codes (M3/M5/M30) and is **not wired to the knowledge pack**.
Resolve a semantic operation through the commissioned profile; never push a
documented default straight into `NcProgram`.

Baseline failure this counters: answering "vacuum pump 1 on" with
``blocks.push(vec![NcWord::M(10)])`` because "9412 defaults to 10". Correct on
one machine, wrong on the next — M10 is `documented_default`, `configurable: true`.

## Resolution recipe

1. Name the semantic operation, e.g. `vacuum.pump.1.on`.
2. Look up its default + parameter in
   `docs/lnc-woodworking-knowledge/data/m-code-mappings.json`
   (`default_code`, `parameter_id`, `configurable`, `required_capability`).
3. Check `configured_code` on the target machine's commissioned profile.
   Uncommissioned (null) → emit a diagnostic (`GEN_COMMISSIONING_MISMATCH`
   pattern in `post/lnc.rs`), never the default.
4. Emit `NcWord::M(resolved)` as its own block in `lnc.rs` style
   (`vec![NcWord::M(10)]` → wire line `M10\r\n`; `pad_gm` pads only values < 10,
   so M5 renders `M05` — see `post/blocks.rs::format_code` and `post/tests.rs`).
5. Extend the independent verifier (`post/verify.rs`, `parse` + `replay`) to
   cover the new emission; add a golden test in `post/tests.rs`.

Fixed (non-configurable) codes per §4.1: M15 auto load, M17 auto unload,
M16 load+unload. Everything in the 94xx parameter range is configurable.

## Lookup map

| Need | File |
|---|---|
| M-code default + param + capability | `data/m-code-mappings.json` (48 entries, `source` on each) |
| Human M-code table | `documentation/06-woodworking-m-codes.md` |
| Spindle/cylinder/hood codes + waits | `documentation/07-spindle-system.md`, `data/spindle-capabilities.json` |
| Tool numbering (T21–T40 straight, T41–T60 horizontal, T61 saw) | `documentation/09-drilling-and-saw-system.md`, `data/tool-number-conventions.json` |
| Magazine screens + speed-alarm rule | `documentation/08-tool-magazines.md` |
| Vacuum/adsorption + zones A1–F1 | `documentation/11-vacuum-and-workholding.md` |
| Posting/validation rules (V-codes) | `data/validation-rules.json` |
| Resolution + workflow examples | `examples/semantic-operations.example.json`, `tests/m-code-resolution.test-cases.json` |
| Controller vs machine split, series differences | `documentation/02-controller-series.md`, `documentation/22-machine-capability-model.md` |

Sibling pack `docs/lnc-cnc-knowledge/` is the **milling programming manual**
(G-code language) — different controller family, not MW woodworking defaults.

## Common mistakes

- Emitting `default_code` directly for a `configurable: true` entry.
- Treating screenshot values (`observed_example`, e.g. T.NUM=12, 8053=2) as defaults.
- Assuming spindle 1 uses the 94xx table — only spindles 2–4 are tabulated
  (§4.2.1); spindle 1 is standard M03/M04/M05 until commissioned otherwise.
- Confusing §3.2 "M code search" (a breakpoint-search key) with an M-code mapping.
- Citing `docs/lnc-cnc-knowledge/` milling codes for an MW woodworking machine.

## Example

Semantic `spindle.2.cylinder.down` → `m-code-mappings.json`:
`default_code` 40, `parameter_id` 9427, `configurable: true`,
`required_capability: spindle_cylinder`, source §4.2.2 printed p. 25
(`documented_default`). With commissioned code 40 on the target machine,
`lnc.rs` emits `vec![NcWord::M(40)]` → `M40\r\n`; without a commissioned
value it must fail generation, not guess 40.

---
name: plugins-numeric-guest
description: Use when adding or changing a numeric calculator tool in plugins/cabinetmaker-calculator, plugins/tool-assembly-calculator, or examples/desktop-plugin — single-file rustc guests, f64 ABI, micrometre math, NaN-as-invalid.
---

# Numeric guests (single-file rustc)

Packages: `plugins/cabinetmaker-calculator/guest.rs` (199 lines, 16 tools — at the host cap),
`plugins/tool-assembly-calculator/guest.rs` (88 lines, 4 tools), `examples/desktop-plugin/guest.rs`.
Plain `rustc --edition=2024 --target wasm32-unknown-unknown --crate-type cdylib` (see
`scripts/build-all.sh`); no Cargo, no dependencies, no imports, no state — the host runs each
call in a fresh, import-free, fuel-limited Wasmi store.

## ABI contract

- `#[unsafe(no_mangle)] pub extern "C" fn <tool_id>(...) -> f64` — export name must equal the
  manifest tool `id`; one `f64` per declared input, in manifest order; one `f64` result.
- Multi-value returns become sret pointers and are rejected: one tool per output, sharing
  inputs (e.g. `tool_assembly_stickout` / `_gauge` / `_insertion` over one `assembly()` helper).
- Choice inputs cross as the selected option's **ordinal** (`0.0`, `1.0`, …): round it and
  range-check like a count (see `measurement_kind`, 3 options, or `unit(ordinal, factors)`).

## Math conventions (follow the file you are editing)

- Geometry: integer micrometres — `fn micros(mm: f64) -> i64 { (mm * 1000.0).round() as i64 }`
  plus `mm(i64) -> f64`, landing on the host's 0.001 mm resolution.
- Newer scratchpad tools round `f64` results instead: `round_mm` for lengths, `tidy` for
  ratios. Match the surrounding helpers; do not mix styles within one tool.
- Counts/days: `value.round() as i64`, then validate the range before use.

## Invalid input

Return `f64::NAN` early for impossible combinations (non-positive span/count, gaps consuming
the opening, out-of-range ordinal). The host turns `NaN` into the tool's `invalid_input`
message. Never panic, never return infinity; zero is a legitimate result.

## Workflow / verify

1. Edit `guest.rs` **and** its `manifest.json` together (see `plugins-manifest-authoring`) —
   arg order, kinds, min/max, and the export must agree.
2. `rustfmt --edition 2024 --check plugins/*/guest.rs examples/desktop-plugin/guest.rs`
   (`rustfmt.toml`: max_width 110).
3. `./scripts/build-all.sh` must package cleanly (see `plugins-build-package-vendor`).
   There is no test suite in this repo; host acceptance tests live in
   `cabinet-studio-crates/crates/cs-extension-host`.

## Update this skill

When a helper convention (`micros`/`tidy`/`round_mm`), the ordinal encoding, or the
one-tool-per-output rule changes, update this skill and `docs/desktop-plugin-api.md` citations
in the same change. A new package (not a 17th tool in cabinetmaker) is how you add tools past
the cap — note it in `plugins-workspace-router`.

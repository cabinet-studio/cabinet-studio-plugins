# Repository Guidelines

## Project Overview

Public guest sources for Cabinet Studio's desktop Wasm plugin sandbox (`api_version` 1; host is
`cs-extension-host` in the separate `cabinet-studio-crates` repo). Plugins are calculators
only: numeric tools receive entered numbers and return numbers, and the one text tool
(fend) receives an expression string and returns a result string — no job, file, network
or UI access. The desktop apps vendor tagged release artifacts; users may also install any
compatible `.csd-plugin` at runtime. Author contract: `docs/desktop-plugin-api.md`.

## Architecture & Data Flow

- Most plugins are one `guest.rs` + one `manifest.json`: single-file Rust 2024 cdylibs built
  straight with `rustc` for `wasm32-unknown-unknown`. The exception is
  `plugins/fend-calculator/`, a small Cargo project (`src/lib.rs`, edition 2021, pinned
  `fend-core` in `Cargo.lock`) wrapping the fend crate; its MIT text is `LICENSE-fend.md`.
- Build chain: `scripts/build-all.sh` → `rustc … -o /tmp/<name>.wasm` (Cargo build into
  `/tmp` for fend-calculator) →
  `scripts/package-desktop-plugin.py` → `dist/<name>.csd-plugin` (envelope
  `{"manifest":{...},"wasm_base64":"..."}`) + `dist/SHA256SUMS`. `dist/` is gitignored.
- Host flow: load `.csd-plugin` → validate manifest → resolve each tool id to a Wasm export →
  re-validate inputs → run in an import-free, fuel-limited Wasmi store (fresh store per
  calculation) → format each output by `kind` (and optional `units`).
- Guest ABI: export name = manifest tool id; `#[unsafe(no_mangle)] pub extern "C" fn`, one `f64`
  per declared input in manifest order, one `f64` per declared output. Multi-value/sret returns
  are rejected at install time — ship one tool per output instead (see the three
  `tool_assembly_*` exports sharing identical inputs). The text tool instead exports
  `(ptr, len) -> ptr` plus `memory`/`cs_alloc` (see docs).
- `NaN` means "entered values are incompatible" and shows that tool's `invalid_input` text.
  Zero is a valid result; infinity is denied by the host.

## Key Directories

- `plugins/cabinetmaker-calculator/` — built-in package `cabinet-studio.calculator` (16 tools,
  the host maximum: the original `equal_inset_fronts`, `equal_shelf_spacing`,
  `straight_strip_yield`, `convert_length`, plus scratchpad tools for percentages, unit
  conversions, dates, panel diagonal/area, edge banding, overlay fronts and material cost).
- `plugins/fend-calculator/` — built-in package `cabinet-studio.fend` (1 text tool
  `evaluate`, wrapping `fend-core`; the only Cargo project in this repo).
- `plugins/tool-assembly-calculator/` — built-in package
  `cabinet-studio.tool-assembly-calculator` (4 tools: `tool_assembly_stickout`,
  `tool_assembly_gauge`, `tool_assembly_insertion`, `stickout_ratio`).
- `examples/desktop-plugin/` — third-party-style example `example.edge-banding` (1 tool
  `edge_banding`). It is packaged by the build but not embedded by the apps.
- `scripts/` — `build-all.sh` (compile + package + checksums), `package-desktop-plugin.py`
  (envelope packer).
- `docs/desktop-plugin-api.md` — the v1 author contract (manifest schema, ABI, host limits,
  error taxonomy).
- `.github/workflows/build.yml` — CI: build, artifact upload, release attachment on tags.
- `dist/` — local build output, never committed (`.gitignore`: `/dist/`, `*.wasm`, `/target/`).

## Development Commands

```sh
rustup target add wasm32-unknown-unknown   # once; rust-toolchain.toml already pins the target
./scripts/build-all.sh                     # compile + package all four dirs -> dist/ + SHA256SUMS
rustfmt --edition 2024 --check plugins/*/guest.rs examples/desktop-plugin/guest.rs
rustfmt --edition 2021 --check plugins/fend-calculator/src/lib.rs
python3 scripts/package-desktop-plugin.py <manifest.json> <module.wasm> <out.csd-plugin>
```

No test, lint or run command exists: the only Cargo project is fend-calculator and there is
no test suite; `clippy` is configured in `clippy.toml` but nothing invokes it. `build-all.sh` begins with
`rm -f dist/*.csd-plugin` because the packager refuses to overwrite an existing output.

## Code Conventions & Common Patterns

- Pure functions only: no imports, no guest state, no threads/clocks/files; each call gets a
  fresh interpreter store.
- Integer-micrometre math: `fn micros(mm: f64) -> i64 { (mm * 1000.0).round() as i64 }` plus
  `mm(i64) -> f64`; results land on the host's 0.001 mm resolution. (Newer scratchpad tools
  instead round f64 results with `round_mm`/`tidy`.)
- Impossible input → early `f64::NAN` return. Never panic.
- Choice inputs cross the ABI as the selected option's ordinal (`0.0`, `1.0`, …): round and
  range-check like a count (e.g. `measurement_kind`, 3 options, `min` 0 / `max` 2).
- Manifest text is a localized object: `en` required, `zh-Hans` optional (both bundled packages
  localize; the example is English-only). Tool/field IDs match `[a-z][a-z0-9]*(?:_[a-z0-9]+)*`,
  ≤48 bytes, unique within their parent; order is preserved (it is the guest argument order).
- Units: length inputs are always in the current job unit; there is no `UnitsMode` manifest
  field. A length output may set `"units": "opposite"` to display the other unit system
  (`convert_length` is the only user).
- Rust 2024 style (fend guest: edition 2021); `rustfmt.toml`: `max_width = 110`, Unix newlines.

## Important Files

- `docs/desktop-plugin-api.md` — authoritative on manifest/ABI semantics; it wins over
  AGENTS.md and README on conflicts.
- `rust-toolchain.toml` — Rust `1.100.0`, `rustfmt` + `clippy`, target `wasm32-unknown-unknown`.
- `scripts/build-all.sh`, `scripts/package-desktop-plugin.py` — the real build contract.
- `.github/workflows/build.yml` — CI; `softprops/action-gh-release@v2` attaches `dist/*` on
  `v*` tags.
- `.cargo/config.toml` — 7-day registry publish age (consumed by the fend Cargo build) and
  Linux-only mold/ICF link flags.
- `clippy.toml`, `rustfmt.toml`.

## Runtime/Tooling Preferences

- Rust 1.100.0 pinned; `wasm32-unknown-unknown`; plain `rustc` for single-file guests, Cargo
  only for fend-calculator (`--locked`, target dir in `/tmp`).
- Python 3 stdlib only for packaging; POSIX `sh` for the build script (`sha256sum`, falling
  back to `shasum -a 256` on macOS).
- Single-file guests have no dependencies; fend-calculator pins `fend-core = "=1.5.9"` with a
  committed `Cargo.lock`.

## Testing & QA

- No tests exist in this repo. Host-side acceptance tests live in
  `cabinet-studio-crates/crates/cs-extension-host` (separate repo, not runnable here).
- The only automated gate is CI running `./scripts/build-all.sh`; there is no `fmt --check` or
  clippy step in CI.
- Project rule before finishing a guest/manifest change: run `./scripts/build-all.sh` plus the
  `rustfmt --check` commands above, and re-copy the rebuilt artifacts into the host fixture
  (`cabinet-studio-crates/.../tests/fixtures/`) and the apps' `assets/plugins/` (with the
  SHA-256 lines in `PLUGINS-VERSION.txt`) so the byte-identical copies stay in sync.
- Packager guards: manifest ≤128 KiB, wasm ≤1024 KiB (stat-checked before reading), refuses to
  overwrite an input or an existing output, writes deterministic sorted-key JSON.
- Host limits the packager does NOT enforce (keep in mind when changing manifests): whole
  package ≤1536 KiB (1024 KiB wasm becomes ~1365 KiB of base64, plus a ≤128 KiB manifest stays
  under it), Wasm magic/version, 1–16 tools (cabinetmaker is at exactly 16 — adding a tool
  needs a new package), 1–8 inputs per tool, 1,000,000 fuel for numeric calls and 20,000,000
  for text calls, 16 MiB memory.
- Release: tag `vX.Y.Z` (convention only; CI accepts any `v*` tag and compares no versions;
  packages version independently — cabinetmaker is 1.1.0, the rest 1.0.0). The apps pin the
  tag and per-file SHA-256 in their own `assets/plugins/PLUGINS-VERSION.txt`.

Known doc drift:

- `docs/desktop-plugin-api.md` names artifact paths from the app repos
  (`assets/plugins/…`, `examples/desktop-plugin/edge-banding.csd-plugin`) that do not exist in
  this checkout.
- README's "Bundled guests" heading lists the example; it is packaged into `dist/` but not
  embedded by the apps.

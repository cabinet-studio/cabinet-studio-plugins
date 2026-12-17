# AGENTS.md — Cabinet Studio desktop plugins

Public guest sources for the Cabinet Studio desktop (Wasm) plugin sandbox: the host
lives in `cabinet-studio-crates/crates/cs-extension-host`; the apps (cabinet-studio-design,
cabinet-studio-cnc) vendor the packaged artifacts this repo publishes. Plugins are
numeric calculators only — they never touch jobs, files, or NC output.

## Layout (one directory per plugin)

- `plugins/cabinetmaker-calculator/` — `guest.rs` + `manifest.json`
- `plugins/tool-assembly-calculator/` — `guest.rs` + `manifest.json`
- `examples/desktop-plugin/` — `guest.rs` + `manifest.json` (runnable example, not bundled)

`guest.rs`: `extern "C"` `no_mangle` numeric exports, integer-µm arithmetic; a NaN result
is treated by the host as invalid. `manifest.json`: `api_version` 1, tool/field/output
specs, inline `en`/`zh-Hans` `LocalizedText`. There is deliberately no `Cargo.toml`,
`package.json`, or build script in these directories.

## Build/packaging

- Packaged form: `dist/<dir-name>.csd-plugin`, produced only by `./scripts/build-all.sh`,
  which runs per guest dir:
  `rustc --edition=2024 --target wasm32-unknown-unknown --crate-type cdylib -C opt-level=s -C panic=abort -C strip=symbols <dir>/guest.rs -o /tmp/<name>.wasm`
  then `python3 scripts/package-desktop-plugin.py <dir>/manifest.json /tmp/<name>.wasm dist/<name>.csd-plugin`
  (stdlib-only; manifest ≤128 KiB, wasm ≤256 KiB caps mirror the host; refuses to overwrite
  inputs or an existing output). Guests are single-file `rustc` builds by design — no
  `Cargo.toml` per guest. `build-all.sh` also writes `dist/SHA256SUMS`.
- Releasing: tag `vX.Y.Z` (must match each manifest `version`); CI attaches `dist/*` to
  the GitHub Release. Apps pin a tag in `assets/plugins/PLUGINS-VERSION.txt`.

## Rules

- Keep guest exports pure numeric functions with explicit units handling (`UnitsMode` in the
  manifest); form units follow the app's effective `UnitSystem` — no per-plugin unit selectors.
- Manifest text must exist in both `en` and `zh-Hans`.
- After changing a guest/manifest, run `./scripts/build-all.sh` plus
  `rustfmt --edition 2024 --check plugins/*/guest.rs examples/desktop-plugin/guest.rs`;
  the apps' host tests exercise the vendored packages with golden values.

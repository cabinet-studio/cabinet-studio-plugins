# Cabinet Studio desktop plugins

Public guest sources for the Cabinet Studio desktop (Wasm) plugin sandbox
(`api_version` 1). Plugins are calculators only: numeric tools receive entered
numbers and return numbers, and a text tool receives one expression string and
returns one result string — no job, file, network, or UI access. The host
(`cs-extension-host` in [cabinet-studio-crates](https://github.com/cabinet-studio/cabinet-studio-crates))
validates the manifest, runs the guest in a fuel-limited, import-free Wasmi
store, and the apps vendor packaged releases from here.

Bundled guests:

- `cabinetmaker-calculator` — Numi-style scratchpad math plus cabinet values:
  equal inset fronts, shelf spacing, strip yield, length conversion, panel
  diagonal, edge banding length, panel area, overlay front size, material
  cost, percentages, scaling with a percent, length/volume/mass conversion
  and date shift/span.
- `fend-calculator` — a unit-aware expression evaluator wrapping `fend-core`
  (https://github.com/printfn/fend, MIT): `20 ml to tsp`, `20% of 30 cm`,
  `sqrt((600 mm)^2 + (800 mm)^2)`, `@2026-01-01 + 17 days`.
- `tool-assembly-calculator` — tool stickout / gauge length / insertion and
  the stickout-to-diameter ratio.
- `examples/desktop-plugin` — minimal runnable example.

## Build

```sh
rustup target add wasm32-unknown-unknown   # toolchain file pins this too
./scripts/build-all.sh                      # -> dist/<name>.csd-plugin + SHA256SUMS
```

Most guests are one `guest.rs` (single-file `rustc` cdylib, no Cargo project)
plus a `manifest.json`; `fend-calculator` is a small Cargo project wrapping
the `fend-core` crate. `scripts/package-desktop-plugin.py` wraps them into
the `{manifest, wasm_base64}` envelope. Limits mirror the host: ≤1536 KiB
package, ≤1024 KiB wasm, ≤16 tools.

Author contract (manifest schema, exports, units): see
[docs/desktop-plugin-api.md](docs/desktop-plugin-api.md).

## Releases

Tag `vX.Y.Z` (matching each manifest `version`); CI builds and attaches
`dist/*.csd-plugin` + `SHA256SUMS` to the GitHub Release. The desktop apps pin
a tag in `assets/plugins/PLUGINS-VERSION.txt` and embed those exact bytes;
users can also install any compatible `.csd-plugin` at runtime.

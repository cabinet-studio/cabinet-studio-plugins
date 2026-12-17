# Cabinet Studio desktop plugins

Public guest sources for the Cabinet Studio desktop (Wasm) plugin sandbox
(`api_version` 1). Plugins are numeric calculators only: they receive entered
numbers and return numbers — no job, file, network, or UI access. The host
(`cs-extension-host` in [cabinet-studio-crates](https://github.com/cabinet-studio/cabinet-studio-crates))
validates the manifest, runs the guest in a fuel-limited, import-free Wasmi
store, and the apps vendor packaged releases from here.

Bundled guests:

- `cabinetmaker-calculator` — equal inset fronts, shelf spacing, strip yield,
  length conversion.
- `tool-assembly-calculator` — tool stickout / gauge length / insertion and
  the stickout-to-diameter ratio.
- `examples/desktop-plugin` — minimal runnable example.

## Build

```sh
rustup target add wasm32-unknown-unknown   # toolchain file pins this too
./scripts/build-all.sh                      # -> dist/<name>.csd-plugin + SHA256SUMS
```

Each guest is one `guest.rs` (single-file `rustc` cdylib, no Cargo project)
plus a `manifest.json`; `scripts/package-desktop-plugin.py` wraps them into
the `{manifest, wasm_base64}` envelope. Limits mirror the host: ≤384 KiB
package, ≤256 KiB wasm, ≤16 tools.

Author contract (manifest schema, exports, units): see
[docs/desktop-plugin-api.md](docs/desktop-plugin-api.md).

## Releases

Tag `vX.Y.Z` (matching each manifest `version`); CI builds and attaches
`dist/*.csd-plugin` + `SHA256SUMS` to the GitHub Release. The desktop apps pin
a tag in `assets/plugins/PLUGINS-VERSION.txt` and embed those exact bytes;
users can also install any compatible `.csd-plugin` at runtime.

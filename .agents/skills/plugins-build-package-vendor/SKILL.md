---
name: plugins-build-package-vendor
description: Use when building, packaging, formatting-checking, vendoring rebuilt .csd-plugin artifacts into cabinet-studio-crates/design/cnc, updating PLUGINS-VERSION.txt SHA-256 pins, or cutting a release tag for cabinet-studio-plugins.
---

# Build, package, vendor, release

## Build (the only gate chain in this repo)

```sh
rustup target add wasm32-unknown-unknown   # once; rust-toolchain.toml pins it
./scripts/build-all.sh                     # -> dist/*.csd-plugin + dist/SHA256SUMS
rustfmt --edition 2024 --check plugins/*/guest.rs examples/desktop-plugin/guest.rs
rustfmt --edition 2021 --check plugins/fend-calculator/src/lib.rs
```

- `build-all.sh` (POSIX sh): `rm -f dist/*.csd-plugin` first (the packager refuses to
  overwrite), single-file guests via plain `rustc` to `/tmp/<name>.wasm`, fend via Cargo
  `--locked` into `/tmp/<name>-target`, then `package-desktop-plugin.py` per package and
  `sha256sum`/`shasum -a 256` → `dist/SHA256SUMS`. `dist/` is gitignored.
- Packager guards: manifest ≤128 KiB, wasm ≤1024 KiB (stat-checked before reading), refuses
  to overwrite input/output, deterministic sorted-key JSON envelope
  `{"manifest":{...},"wasm_base64":"..."}`.
- There is **no test suite and no clippy step** here; CI (`.github/workflows/build.yml`) runs
  only `./scripts/build-all.sh`. Host acceptance tests live in `cabinet-studio-crates`.
  Do not invent a repo-local test command.

## Vendoring rebuilt artifacts (required after any guest/manifest change)

Byte-identical copies must stay in sync — after a successful build, copy the rebuilt files to:

1. `cabinet-studio-crates` host test fixtures (`crates/cs-extension-host/tests/fixtures/`),
2. each app's `assets/plugins/` in `cabinet-studio-design` and `cabinet-studio-cnc`,
3. and update the SHA-256 lines in each app's `assets/plugins/PLUGINS-VERSION.txt` from
   `dist/SHA256SUMS`.

The example package (`example.edge-banding`) is packaged into `dist/` but **not** vendored
into apps — do not copy it there.

## Release

Tag `vX.Y.Z` (convention only; CI accepts any `v*` and compares no versions) →
`softprops/action-gh-release@v2` attaches `dist/*`. Packages version independently.
Apps pin the tag + per-file SHA-256 in their own `PLUGINS-VERSION.txt` — a release is not
"done" until those pins move.

## Update this skill

When the build chain, packager guards, vendoring destinations, or release flow change, update
this skill, root `AGENTS.md` (Testing & QA / commands), and `docs/desktop-plugin-api.md` path
citations in the same change. Verify destination paths still exist in the sibling repos.

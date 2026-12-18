#!/bin/sh
# Build every desktop plugin guest to a packaged dist/<name>.csd-plugin.
# Guests are single-file cdylibs on purpose (no Cargo project per guest);
# see AGENTS.md for the recipe this mirrors.
set -eu
cd "$(dirname "$0")/.."
mkdir -p dist
rm -f dist/*.csd-plugin
for dir in plugins/cabinetmaker-calculator plugins/tool-assembly-calculator plugins/fend-calculator examples/desktop-plugin; do
  name=$(basename "$dir")
  if [ -f "$dir/Cargo.toml" ]; then
    # Cargo guests (fend-calculator wraps fend-core) build to a target dir in
    # /tmp so no build artifacts land in the repo; every Cargo guest names its
    # lib `guest` (see its Cargo.toml).
    CARGO_TARGET_DIR="/tmp/$name-target" cargo build --release --locked \
      --target wasm32-unknown-unknown --manifest-path "$dir/Cargo.toml"
    cp "/tmp/$name-target/wasm32-unknown-unknown/release/guest.wasm" "/tmp/$name.wasm"
  else
    rustc --edition=2024 --target wasm32-unknown-unknown --crate-type cdylib \
      -C opt-level=s -C panic=abort -C strip=symbols \
      "$dir/guest.rs" -o "/tmp/$name.wasm"
  fi
  python3 scripts/package-desktop-plugin.py "$dir/manifest.json" "/tmp/$name.wasm" "dist/$name.csd-plugin"
done
if command -v sha256sum >/dev/null 2>&1; then
  (cd dist && sha256sum *.csd-plugin > SHA256SUMS)
else
  (cd dist && shasum -a 256 *.csd-plugin > SHA256SUMS)
fi
cat dist/SHA256SUMS

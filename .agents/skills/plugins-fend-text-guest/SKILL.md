---
name: plugins-fend-text-guest
description: Use when changing the fend calculator text guest (plugins/fend-calculator) — fend-core pin bumps, the cs_alloc/evaluate text ABI, result-length cap, or its Cargo.toml/Cargo.lock.
---

# Fend text guest (the Cargo exception)

`plugins/fend-calculator/` is the only Cargo project in this repo: `src/lib.rs` (edition 2021,
53 lines) wrapping `fend-core` — pinned exactly as `fend-core = "=1.5.9"` in `Cargo.toml`,
committed `Cargo.lock`, MIT text in `LICENSE-fend.md`. Package `cabinet-studio.fend` (v1.0.0),
one text tool `evaluate`. Every other guest is a single `rustc` file; do not "fix" this one
into that shape.

## Text ABI (differs from numeric guests)

From `docs/desktop-plugin-api.md`: the host writes the expression into memory from `cs_alloc`,
calls `evaluate(ptr, len)`, reads back a u32 little-endian length prefix + UTF-8 result.

- `cs_alloc(len: i32) -> i32`: returns writable guest-memory pointer, `-1` for `len < 0`.
  The buffer is **leaked on purpose** (`core::mem::forget`) — the whole store is discarded
  after the single call. Do not "fix" the leak.
- `evaluate(ptr, len) -> i32`: `-1` on any failure (bad ptr/len, non-UTF-8, fend error,
  result > `MAX_RESULT_BYTES` = 512) — the host surfaces `-1` as the manifest's
  `invalid_input` text. A **fresh `fend_core::Context` per call** (no retained state, matching
  numeric guests).
- Result buffer uses the same leak rationale; length prefix is `u32` LE.

## Build specifics

- `scripts/build-all.sh` builds it with `cargo build --release --locked --target
  wasm32-unknown-unknown`, `CARGO_TARGET_DIR` under `/tmp/<name>-target` so no artifacts land
  in the repo; the lib must stay named `guest` (`[lib] name = "guest"`, cdylib) or the copy
  step breaks.
- Release profile in `Cargo.toml` is load-bearing: `opt-level = "z"`, `lto = true`,
  `strip = "symbols"`, `panic = "abort"` (wasm size counts against the 1024 KiB cap).
- `.cargo/config.toml` sets a 7-day registry publish age — a fresh `fend-core` release may be
  unresolvable until it ages, or with
  `CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow cargo update`.

## Changing the pin

1. Bump the exact `=x.y.z` in `Cargo.toml`, regenerate `Cargo.lock` (`cargo update -p fend-core`
   path in `plugins/fend-calculator/`), re-check `LICENSE-fend.md` still matches upstream.
2. Keep the `-1` failure surface and 512-byte cap unless the host contract changes — update
   `docs/desktop-plugin-api.md` first if it does.
3. Verify: `rustfmt --edition 2021 --check plugins/fend-calculator/src/lib.rs`, then
   `./scripts/build-all.sh`.

## Update this skill

When the pin policy, ABI, caps, or build flags change, update this skill, root `AGENTS.md`
(fend bullet), and the docs citation in the same change.

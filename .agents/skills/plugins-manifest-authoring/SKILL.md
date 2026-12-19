---
name: plugins-manifest-authoring
description: Use when creating or editing any manifest.json in this repo (plugins/*/manifest.json, examples/desktop-plugin/manifest.json) — tool/field ids, localized name/description/invalid_input text, input kinds and min/max, units, or host-limit questions.
---

# Manifest authoring

Authoritative contract: `docs/desktop-plugin-api.md` — read the relevant section before
editing; it wins over this skill. Every package dir has `manifest.json` with `api_version: 1`.

## Shape (see any existing manifest)

- Package: `id` (e.g. `cabinet-studio.calculator`), `version`, localized `name`/`description`,
  `tools[]`. Versions are per-package and independent (cabinetmaker 1.1.0, others 1.0.0).
- Tool: `id`, localized `name`/`description`, `inputs[]`, `outputs[]`, `invalid_input`.
  Input order **is** the guest argument order — reorder only with the guest signature.
- Localized text is an object: `en` required, `zh-Hans` optional. The example package is
  English-only; bundled packages localize. Keep both locales' meaning in sync when editing text.

## Ids and fields

- Tool/field ids match `[a-z][a-z0-9]*(?:_[a-z0-9]+)*`, ≤48 bytes, unique within their parent.
- Input `kind`: `length` (always entered in the current job unit — there is no `UnitsMode`
  field), `count`, `text`, etc. (full enum in the docs). Every numeric input carries `min`/`max`;
  length inputs use `min: 0.001` sentinel-style bounds as in existing manifests. Text inputs
  use `min: 0, max: 0` (see fend's `expression`).
- Choice inputs declare their options; the guest receives the selected **ordinal** — keep
  option order and guest match arms in lockstep.
- A length **output** may set `"units": "opposite"` to display in mm↔inch swapped
  (`convert_length` is the only user — do not sprinkle it).

## Host limits to respect (packager enforces only some)

1–16 tools per package (**cabinetmaker is at exactly 16** — a new tool needs a new package),
1–8 inputs per tool, manifest ≤128 KiB, wasm ≤1024 KiB, whole package ≤1536 KiB.
Guest-internal caps mirror the manifest (bounds in the guest must not be tighter than
manifest min/max, or valid host input returns `NaN`).

## Workflow / verify

1. Edit manifest + guest signature together; keep `invalid_input` text honest (it is what
   `NaN`/`-1` shows the user).
2. `./scripts/build-all.sh` — the packager validates size, refuses overwrites, and fails
   loudly on truncation. No JSON schema command exists in this repo; the build + host tests
   in `cabinet-studio-crates` are the gate.

## Update this skill

When the docs contract adds a field/kind/limit, update this skill in the same change and
re-check every example above against the live manifests (esp. the `units` and tool-cap claims).

---
name: plugins-workspace-router
description: Use when starting any task in cabinet-studio-plugins and you need the owning package, skill, doc, or sibling repo, or when a change crosses guest code, manifest, packaging, or vendoring into the host/apps.
---

# Cabinet Studio plugins — workspace router

Start here for any task in this repo. This repo ships **calculator guests only** for
Cabinet Studio's desktop Wasm sandbox (`api_version` 1): no job, file, network, or UI
access, no cabinetry rules. The host is `cs-extension-host` in sibling
`cabinet-studio-crates`; desktop apps in `cabinet-studio-design` / `cabinet-studio-cnc`
vendor tagged release artifacts from `dist/`.

Authority order on conflict: `docs/desktop-plugin-api.md` > root `AGENTS.md` > these skills.

## Which package owns the task

| Task area | Where |
| --- | --- |
| Numeric tools (lengths, counts, costs, dates) | `plugins/cabinetmaker-calculator/` — `guest.rs` + `manifest.json`, package `cabinet-studio.calculator` (v1.1.0), **16 tools = host maximum** |
| Tool/holder assembly dimensions | `plugins/tool-assembly-calculator/`, package `cabinet-studio.tool-assembly-calculator` (4 tools, one export per component) |
| Text expression calculator | `plugins/fend-calculator/` — the only Cargo project; see `plugins-fend-text-guest` |
| Third-party author example | `examples/desktop-plugin/` (`example.edge-banding`) — packaged by the build, **not** embedded by apps |
| Build/packaging/checksums | `scripts/build-all.sh`, `scripts/package-desktop-plugin.py` → `dist/*.csd-plugin` + `dist/SHA256SUMS` (gitignored) |
| Manifest/ABI contract | `docs/desktop-plugin-api.md` |

Skill routing: guest math/ABI → `plugins-numeric-guest`; fend → `plugins-fend-text-guest`;
any `manifest.json` edit → `plugins-manifest-authoring`; build/vendor/release →
`plugins-build-package-vendor`.

## Invariants that span packages

- Export name = manifest tool `id`; argument order = manifest `inputs` order.
- Numeric guest: one `f64` per input, one `f64` per output. Multi-value/sret returns are
  rejected at install — ship one tool per output (the three `tool_assembly_*` exports).
- `NaN` = "entered values incompatible" (host shows that tool's `invalid_input`); zero is a
  valid result; infinity is denied by the host. Never panic.
- Host limits (packager does not enforce all): 1–16 tools/package, 1–8 inputs/tool,
  package ≤1536 KiB, wasm ≤1024 KiB, manifest ≤128 KiB.

## Update this skill

When a package is added/removed/renamed, a tool count hits a cap, or vendoring targets move,
update this router, the README index table, and root `AGENTS.md` in the same change.
Re-verify package ids/versions against the `manifest.json` files first.

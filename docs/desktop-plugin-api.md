# Desktop plugin API (v1)

A desktop plugin is one UTF-8 JSON `.csd-plugin` file containing a manifest and an import-free
WebAssembly module. It contributes labelled numeric calculators to the Plugins window; it receives
only the values the user typed and returns one number per declared tool output. Plugins are separate from
the compile-time `csd-plugin` traits used inside the engine.

## Package format

```json
{"manifest":{...},"wasm_base64":"<RFC 4648 standard, padded base64>"}
```

No archives, native libraries, paths, URLs or extra keys. The whole file may be at most
1536 KiB and the decoded module at most 1024 KiB. The module must start with the Wasm magic
`\0asm` and core module version 1.

## Manifest

```json
{
  "api_version": 1,
  "id": "example.edge-banding",
  "version": "1.0.0",
  "name": {"en": "Edge Banding Allowance", "zh-Hans": "封边余量"},
  "description": {"en": "Total banding length."},
  "tools": [
    {
      "id": "edge_banding",
      "name": {"en": "Edge Banding Allowance"},
      "description": {"en": "Total length including an allowance per edge."},
      "inputs": [
        {"id": "edge_mm", "label": {"en": "Edge length"},
         "kind": "length", "min": 0.001, "max": 1000000},
        {"id": "edge_count", "label": {"en": "Number of edges"},
         "kind": "count", "min": 1, "max": 1000},
        {"id": "allowance_mm", "label": {"en": "Allowance per edge"},
         "kind": "length", "min": 0, "max": 1000000}
      ],
      "outputs": [{"label": {"en": "Total banding"}, "kind": "length"}],
      "invalid_input": {"en": "Check the measurements."}
    }
  ]
}
```

`api_version` is the integer `1`. `version` has three dot-separated unsigned decimal components,
each fitting `u32`, with no leading zero except `0` itself. Package IDs have at least two
dot-separated segments, each matching `[a-z][a-z0-9]*(?:-[a-z0-9]+)*`, and are at most 80 bytes.
The `cabinet-studio.` prefix is reserved for built-in packages. Tool and field IDs match
`[a-z][a-z0-9]*(?:_[a-z0-9]+)*`, are at most 48 bytes, and are unique within their parent. Order is
preserved: it is the guest argument order and the form field order.

All display text (`name`, `description`, labels, `invalid_input`) is an object with a required
`en` string and an optional `zh-Hans` string; English is the fallback. Text cannot be blank and
cannot contain control or bidi-control characters. Descriptions and `invalid_input` are at most
512 UTF-8 bytes; names and labels are at most 96. Unknown or duplicate fields are rejected.

Each package declares 1–16 tools; each tool declares 1–8 inputs. Every input has finite inclusive
`min` and `max` with `min <= max`. General numeric bounds must lie in `[-1e9, 1e9]`; `length`
bounds must lie in `[-1000000, 1000000]` mm. `count` bounds must be integral and non-negative.
`kind` is `length` (mm), `count` (exact integer), `number` (unitless), `choice` or `text`. A tool declares
`outputs` (1–8 entries); each output has `label` and `kind` (`length`, `count` or `number`), plus
an optional `units`: `same` (the default) or `opposite`. `opposite` is legal only for a `length`
output and displays that result in the other unit system from the current job setting; length
inputs are always entered in the current job setting. The singular
`output` field no longer exists: hosts reject it as an unknown field — repackage with `outputs`.
Length inputs are accepted at 0.001 mm resolution; length results are displayed to at most
3 mm or 4 inch decimals.

A `number` input or output may also set `"display": "date"` (`plain` is the default and may be
omitted) to be shown as a calendar date instead of a plain number. The value on the wire is a
whole day count since 1970-01-01, negative for earlier dates, so guests do date arithmetic with
ordinary `f64` math; the host renders `YYYY-MM-DD` and gives date inputs a date field. `date` is
rejected on any other kind.

A `choice` input declares `options` (2–8 localized labels; `options` on any other kind is
rejected) and renders as a selector in the host form. Its value crosses into the guest as the
selected option's ordinal (`0.0`, `1.0`, …) in input order — guests must round and range-check it
like `count`. `min`/`max` are still required on choice fields (use `0` and `options.len() - 1`); hosts reject any other choice bounds.

## Guest interface

Each tool ID is an exported function with one `f64` per input in declared order returning as many
`f64` values as the tool declares `outputs` (wasm multi-value; a guest compiled to a single
struct/sret return is rejected at install time — declare one tool per output instead):

```rust
fn micros(mm: f64) -> i64 {
    (mm * 1000.0).round() as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn edge_banding(edge_mm: f64, edge_count: f64, allowance_mm: f64) -> f64 {
    let total = (edge_count.round() as i64) * (micros(edge_mm) + micros(allowance_mm));
    if total > 1_000_000_000 { f64::NAN } else { total as f64 / 1000.0 }
}
```

### Text tools

A tool may instead declare exactly one `text` input and one `text` output (`min`/`max` must be
`0`/`0`); text never mixes with numeric fields. The guest export then has signature
`(ptr: i32, len: i32) -> result_ptr: i32` and the module must also export `memory` and
`cs_alloc(len: i32) -> ptr: i32`, which hands out writable guest memory. The host writes the
expression (at most 1024 UTF-8 bytes) at the allocated pointer, calls the tool, and reads a
`u32` little-endian length followed by the UTF-8 result (at most 512 bytes) at the returned
pointer. Returning `-1` — or an empty result — means "cannot evaluate" and shows the tool's
`invalid_input` text. Text calls get a 20,000,000 fuel budget instead of 1,000,000; the store is
still fresh per call, so no state crosses expressions. The bundled `fend-calculator` guest wraps
the `fend-core` crate (MIT) this way; it is a Cargo project, unlike the single-file guests.

Standalone Rust 2024 source, no workspace crates, no file, network, thread, clock or other OS
access. The module must have no imports (including WASI), no start section, no pointers, no host
object handles and no persistent guest state. Every declared export is checked at install/enable
time; other exports are ignored. A fresh interpreter store is used per calculation. The host allows no more than 1,000,000 fuel for instantiation and a numeric call (20,000,000 for a text
call), one instance, one memory up to
16 MiB, one table up to 1024 entries, and traps on growth failure; tail calls, memory64,
multi-memory and custom page sizes are disabled. Inputs are validated again by the host before
the call. Returning NaN means "these entered values are incompatible" and shows that tool's
`invalid_input` text. Infinity, fractional counts and results outside the output kind's range
are denied as host errors. Zero is a valid result. The host never displays raw guest or
interpreter error text.

## Build and package

Install the pinned target once, compile the guest, then package it (Python 3, standard library
only):

```sh
rustup target add wasm32-unknown-unknown
rustc --edition=2024 --target wasm32-unknown-unknown --crate-type cdylib -C opt-level=s -C panic=abort -C strip=symbols guest.rs -o module.wasm
python3 scripts/package-desktop-plugin.py manifest.json module.wasm plugin.csd-plugin
```

The packager writes sorted keys, compact separators, UTF-8 and LF, so rebuilding the same inputs
is byte-for-byte reproducible. Guest sources live in `plugins/cabinetmaker-calculator/` (the
built-in package, checked in as `assets/plugins/cabinetmaker-calculator.csd-plugin` and embedded by
the app) and `examples/desktop-plugin/` (a third-party-style package, checked in as
`examples/desktop-plugin/edge-banding.csd-plugin`). Ordinary desktop, bundle and cross-builds do
not need Python, the Wasm target or a nested compiler.

## Install and manage

Open **Plugins** from the activity rail, choose **Install from file…** and pick a
`.csd-plugin`. Local packages live in the `plugins` directory under the application data directory
(`CABINET_STUDIO_HOME` overrides that base in tests) as `pkg-<id>.csd-plugin`; disabling renames
it to `pkg-<id>.csd-plugin.disabled`. Installation never overwrites an existing ID, never upgrades
automatically, and a conflicting enabled/disabled pair is reported instead of deleted. Disable
and re-enable take effect without restarting the app; **Reload plugins** rescans, and
**Uninstall…** removes exactly the selected local file. A disabled or invalid package has no
runnable form. Install only packages from sources you trust.

## Errors

Host errors are short localized messages, not guest-controlled text. A malformed file is
`InvalidPackage`; unsupported `api_version` is `UnsupportedApi`; bad or reserved/duplicate IDs
are `InvalidId`, `ReservedId` or `DuplicateId`; schema, export and Wasm capability failures are
`InvalidManifest`, `InvalidWasm` or `Capability`; fuel exhaustion, traps and invalid inputs are
`Exhausted`, `Trap`, `InvalidInput` or `IncompatibleInput`. A tool spec that changed since the
form was opened reports `Changed` and requires a reload; a removed, disabled, conflicting, locked,
over-limit or unavailable store reports `Missing`, `Disabled`, `Conflict`, `Busy`, `TooMany` or
`Storage`. A missing data directory leaves built-in tools usable and disables local management.

### Error detail

Every host error also carries a short diagnostics `detail` (capped at 240 characters): the
underlying trap, validation, or I/O error text. The user-facing message is always selected by
the error kind above and localized by the app; `detail` exists only in logs and diagnostics and
is never shown in the UI, and guests never see either. Manifest rejections name the first
violated rules with their field paths in the detail (for example `tools[1].id: duplicate tool
id`), so an author can find every problem from one log line; the host API also exposes them
all at once as `Manifest::issues()`.

### Logging

Guests cannot log: they run import-free, and returning `NaN` (incompatible input) versus
trapping or exhausting fuel is their only signal. The host instead emits `tracing` events for
call outcomes, including fuel used, and the desktop apps record `plugin.calculate` and
`plugin.worker` diagnostics events (outcome, error kind, duration) in their F12 debug panels.
Entered expressions, results, and input values are never written to logs — only ids, counts,
durations, and error kinds.

## Compatibility

Host v1 accepts only `api_version: 1`. Increment the API version for any incompatible change to
the package schema, field semantics or guest ABI; the host must explicitly opt into the new
version. Adding a new tool or an optional manifest field is compatible.

## Not included

No job, selection or setting is sent to a guest, and no guest can read or edit a job. There is no
native access, no guest-provided or custom UI, no package signing, no download or update
mechanism, and no marketplace. The embedded interpreter grants no capabilities; it is a sandbox
for numeric contributions, not process isolation.

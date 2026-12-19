---
name: lnc-gcode
description: Use when generating, changing, or verifying LNC G-code output in cabinet-studio-cnc (post emitter, modal state, independent verifier), or when deciding whether a word, cycle, or sequence is safe to emit for the LNC target.
---

# LNC G-code Emit and Verify

Emission law comes from ADR 0003 plus the closed `PostTarget` packet (`crates/cnc-core/src/post/`): `lnc.rs` owns the LNC recipe, `modal.rs` the modal emitter, `verify.rs` the independent byte-level replay. `docs/lnc-cnc-knowledge/` supplies manual evidence; it never authorizes emission by itself.

## When to use

- Add or change emitted words, init/end sequences, or modal suppression in `lnc.rs`/`modal.rs`.
- Extend `verify.rs` replay coverage or its accepted-word set.
- Decide whether a canned cycle, compensation mode, or M function may be emitted.
- Diagnose `NC_UNSUPPORTED_WORD`, `NC_INITIALIZATION`, or emitter/verifier disagreement.

Do not use this for controller reference lookups; use the `lnc-controller` skill.

## Quick reference

| Item | Value |
| --- | --- |
| Recipe | `crates/cnc-core/src/post/lnc.rs` (fixed G21/G90/G17/G94/G54/M5 header; G0–G3, M3+S/M5, T+G43 H, M30 only; never M8) |
| Modal emitter | `crates/cnc-core/src/post/modal.rs` (metric-only startup gate, one latch per group, unknown initial state) |
| Verifier | `crates/cnc-core/src/post/verify.rs` (requires init `[21,90,17,94]`; replays bytes, rejects unknown semantics) |
| Evidence gate | `docs/adr/0003-lnc-post-target-and-verification.md` (no packet evidence, no LNC-compatible claim) |
| Rule catalogue | `docs/lnc-cnc-knowledge/data/validation-rules.json` (42 rules) |

```sh
cargo test --locked -p cnc-core post
```

## Invariants

- Generate only from `ValidatedMotion`; the post adds no motion and reads no caller-supplied "validated" data.
- Modal state starts unknown: every program emits the full init sequence, and no behavior depends on a previous program.
- One latch per modal group; a word is suppressed only when the same target-defined state is already known. Emit cancellations explicitly (G80/G40/G49/G67/G69/G50).
- Canned cycles are not emitted until the packet documents their semantics and the verifier can replay them; explicit rapid/feed moves are the default (ADR 0003 §9).
- Never emit: G20, M08, bare-R G51, T-words beyond the packet's tool-change recipe, parameter `0131`, or either side of the `170000-vs-160000` / `170003-vs-160010` conflicts.
- Compensation (if ever admitted) keeps entry/cancel linear-only per `09-tool-compensation.md`, and applies each bias exactly once per axis; simultaneous G41/G42 + G43/G44 on one block range is needs-review.
- The verifier parses bounded final bytes with its own representation; it may share type definitions and physical predicates, never the emitter's program, modal state, or formatting path.
- Text rules are target-pinned (encoding, newlines, decimals, comments); comments are ASCII-sanitized, target-enabled, and never carry executable intent.

## Proof

```sh
cargo test --locked -p cnc-core post
cargo run --locked -q -p cnc-cli --bin cnc -- --help
```

Expected: post unit tests green (G21→G20 mutation still fails `NC_INITIALIZATION`), CLI help lists the NC commands if any exist.

## Common mistakes

- Letting the verifier import the emitter's `NcProgram` or modal state: replay must start from bytes.
- Assuming G80/G40 resets are implicit: the emitter must write every cancel the program relies on.
- Treating verifier acceptance as machine readiness: it proves byte-level self-consistency, not travel, tooling, workholding, or PLC behavior.
- Widening the M set (M8/M3 variants) or adding cycles because "the manual documents them": manual evidence plus packet confirmation plus verifier replay, in that order.

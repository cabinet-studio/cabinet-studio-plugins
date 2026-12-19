# cabinet-studio-plugins — project skills index

Project-specific skills for **this repo only** (public Wasm guests for Cabinet Studio's
desktop plugin sandbox). One directory per skill, `SKILL.md` inside. Generic/vendored
skills that happen to live elsewhere are not project authority — these are.

| Skill | Scope |
| --- | --- |
| `plugins-workspace-router` | Start here: which package/dir owns a task, sibling repos, authority order |
| `plugins-numeric-guest` | Single-file `rustc` numeric guests: ABI, integer-micrometre math, `NaN` contract |
| `plugins-fend-text-guest` | The one Cargo/text guest: `fend-core` pin, `cs_alloc`/`evaluate` protocol |
| `plugins-manifest-authoring` | `manifest.json` schema, localized text, ids, host limits |
| `plugins-build-package-vendor` | `build-all.sh`, packager, rustfmt gates, vendoring artifacts + SHA-256 pins, release |

## Agents may update these skills

Yes — expected. If your change renames a tool/field, moves a path, changes a command, limit,
or verification step, update the related skill in the **same change**:

1. Re-read the cited code/manifest and `docs/desktop-plugin-api.md` first (it wins over
   `AGENTS.md`, README, and these skills on ABI/manifest semantics); every path/name/command
   in the skill must exist after your change.
2. Keep skills short and procedural: when to trigger, what to read, the workflow, the traps,
   how to verify, and a short "Update this skill" section. Link to `AGENTS.md` /
   `docs/desktop-plugin-api.md` instead of copying them.
3. Update the table above if you add/rename/remove a project skill.
4. Say in your final report which skill you updated and what you verified.

Do not record plugin-repo facts in generic skills — put them here.

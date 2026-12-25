# energy-editor status and hand-over

## Now (2026-12-24, ~12:50)

Build 1 faults fixed in live (authority rows by energy-main at 12:24; `pack::snapshot::ArtifactPack` imports). No cargo until build 2 reports; the tree check in a clone of 587baaf29039 was stopped before any crate was checked, clone removed. energy-engine read found nothing for build 2 (compile-read-build2.md); unmounted files use 18 action ids that editor-commands does not define, add them before mounting.

## Earlier (2026-12-24, ~11:00)

No cargo until energy-browser writes: it builds the component from sealed tree `~/.l/3f08/c/6ff8fe030bcf` (`energy-tree.md`) and sends compile errors. Fix them in live (one Sonnet 5.6 agent per crate, adapt our code to the tree's older framework), then tell energy-browser which files changed. No mounts, no new features.

Live check of 101 crates (10:04 to 10:46): framework units only, no error, ended for the tree check; live `semio-plugin` does not compile (`provisional_revisions`). Reading review fixed `editor-commands` (`💬️descriptions`) and the IFC importer (`Note` strings, `bim-model-examples` dependency).

Scripts: `editor-check.sh` (live; `EDITOR_JOBS`, `EDITOR_LOCKED=1`), `editor-tree-check.sh <digest>` (clone of a sealed tree). The tables below are the older state.

## Compiles

| What | State |
| --- | --- |
| Five engine-free artifact crates (native-derive, snapshot-bridge, diff-splice, diff-patch, snapshot-sqlite-admission) | `check --tests` green (before the crate splits) |
| 79 artifact crates (`editor-check-order.txt`, plus the split crates) | never reached: the check ran 449 units without an energy error and was ended for the BIM pause |
| 17 artifact crates (editor, session, results, io, root and others) | unblocked: all engine libraries pass `check --lib` except `semio-s-plugin-energy-epw`, which fails in the shared framework plugin `🗃️document` (missing `STALL_WAIT_CREDIT_US`, changed 04:35 by another owner) |
| `wasm32-wasip2` | not checked (energy-main gives the go) |
| Rust tests | none run |
| Python oracles, JSON/schema checks, publication and results TypeScript twins | passed (`editor-checks.md`; twins by energy-browser) |
| Gesture, open-with and natural-file TypeScript tests | not run |

## Commands, in order (no cargo while `.cache/energy-goal/no-cargo` exists)

1. From the repository root: `sh '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/editor-check.sh'` (refreshes the artifact lock, then `check --lib --keep-going`; log `.cache/energy-goal/editor-batch-check.log`).
2. Bridge lock: `repo cargo --store=shared --configuration=prototype -- update --manifest-path '✏️s/🔌️plugins/🔋️energy/🏭️bridge/Cargo.toml' --workspace --offline`.
3. Fix the whole batch (one agent per crate), repeat 1.
4. When the engine libraries are green: the 17 remaining crates, then `--tests`, then `test`. Manifest: `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/Cargo.toml`.
5. `repo run @semio-tech/dsl-derive-rs:generate`; `SEMIO_ENERGY_WRITE_FIXTURES=1` run of the window-layer and SHW mutation tests.
6. Mount.

Refresh the lock after every manifest edit. A check stopping in a shared crate: send energy-main crate, error and file time; do not edit it.

## Mounted and not mounted

Mounted (written today, uncompiled): model authoring, direct 3D editing, results window, weather and run settings, import/export, the UI defect fixes, the "weather file is not open" message, the crate splits.

Not mounted: everything in `mount-plan.md` (wave A rows 1, 3, 6 and energy-browser's rows, wave B, rows 5+7 display, step 1c weather in the model, doors, compact move), sources in `wave-a.md` and `wave-b.md`.

Start: `mount-plan.md` step 0 (workspace and tests green), then step 1 (ledger layout, with energy-engine) and step 1c. Read "Review 2" first. New verbs go at the END of the enum and roster.

## Crate splits (applied, `crate-splits.md`)

`mut-window-layer-gas`, `mut-model-weather`, `editor-window-model-gestures`, `editor-window-model`, `editor-window-results`, `mut-door-properties` (mut-door is unmounted). energy-browser counts no energy crate over in files or bytes; twelve mutation families at 29 to 30 of 32 files (`crate-limits.md`). `xlsx-change.md` must NOT be applied. Recount with the repo counter after the lock refresh.

## Open decisions and items

| Item | State |
| --- | --- |
| `ZoneEquipmentAssignment.design` | energy-engine holds it until the artifact compiles and tests; editor makes the artifact-side edits |
| Schema change | weather, doors, compact mutations; HVAC inputs deferred |
| Viewer config/presence schemas reuse the editor `$id` | open |
| `🚪️io/🪶️sqlite/📸️snapshot/🧪️tests` | targets the wrong snapshot type; fix at first compile |
| Third-party validation for the row 2 and row 6 oracles | missing (numpy is in `.venv`) |

## Known gaps

| Gap | Reason / where |
| --- | --- |
| Own weather in a run | A linked EPW read needs an open document with a hub lease; local files never get one. The replacement (weather stored in the model, step 1c) is written, unmounted, gated by its deciding test. Until then: built-ins only (Denver TMY3, design days). `link-read-closed.md`, `link-read-local.md` |
| Linked read, native | no reader mounted (executor written, unmounted) |
| HVAC inputs (hot water, plant, air loops) | 3 of 17 mutations; the native derive lacks set/clear, nested replace and two-field rules; reported as ignored in runs (`hvac-inputs.md`) |
| Compact mutations | energy-browser's; its `🧭️selection` kernel needs `📐️geometry`/`🏗️building` moved first, with path updates for the doors and arrange modules |
| Weather in epJSON/IDF export | not included, named in a notice (part of step 1c) |
| Native wgpu shell | Open File extensions and weather binding not wired |

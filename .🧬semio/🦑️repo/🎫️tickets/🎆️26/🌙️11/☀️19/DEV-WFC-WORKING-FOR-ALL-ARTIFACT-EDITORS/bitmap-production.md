# 🖼️ WFC bitmap editor — production notes

## State

Implementation written; **not yet compiled or tested with the latest changes** (see "Verification").

## Behaviour implemented

- **Watching a run:** the fill payload carries per pixel candidate colour counts and blends (outputs up to 16 384 pixels) plus the active pixel, the propagation wave, the contradiction and the last backtrack. The output window paints blends, a hatch cue (diagonal 2–3, cross more), counts when zoomed in, and outlines for activity.
- **Hand collapse:** `pin-cells`, `restrict-cells`, `release-cells`, `keep-preview`, `collapse-selected`. `pin-pixel`, `unpin-pixel`, `pin-preview`, `pin-solution` and `clear-pins` commands are gone; releasing with nothing selected frees everything. `pin-solution`/`pin-pixel`/`unpin-pixel` remain as document mutations.
- **Partial collapse:** new `restricted` document rows and the `restrict-pixels` mutation in every representation.
- **Collapse selected:** a second tool `collapse` reads `collapse_cells` from the output window configuration; the solve cache carries a decided mask.
- **Selection:** one domain `cell` (output pixels `x:y`, sample pixels `s:x:y`, colours `color:i`): click, shift/ctrl click, marquee (host-drawn), arrow keys, shift+arrows, mod+a.
- **Linked views:** selected output pixels mark their source sample pixels; selected sample pixels or colours mark output pixels.
- **Inspector:** Details tab, `📌️panels/🔍️inspection`.
- **Keys:** delete/backspace release, enter collapse selected, p keep.
- **Solver fix:** pins, restrictions and ground now admit every pattern anchored on the colour (pins previously allowed a single pattern).

No framework or engine change was made.

## Verification

| Check | Result |
| --- | --- |
| Python reference replay of mutation fixtures | 0 failures (before the UI work) |
| `validate-notices.ts` | bitmap 29/29, no problems |
| `check-tool-declarations.py` | lists ids declared through non-literal helpers (`canvas*`, `setCamera` as before; `select-*`, `extend-*` new); the script cannot see them |
| `repo cargo check/test` | **blocked**, see below |
| TypeScript tests | pending |

### Blocker

Every `repo cargo` run fails in the `assets-build` producer: `external 🔣️shortcodes.json catalog is stale`. `🧰️framework/🔨️modules/🖼️assets/🔣️icons/🔣️shortcodes.json` was changed by another worker on 2026-12-22 15:36 (26 new catalog ids such as `armchair`, `door-open`, `fence`) without the matching SVG files in this checkout.

## Files touched

- `🏅️standards/🔖️1/🪆️subsets/✳️any/`: `🧬️schema` (snapshot, diff, mutations incl. `🚧️restrict-pixels`, `💡️inferences/🧮️board`), `🚪️io` codecs, `🔮️oracles`, feature file, Python reference, 61 JSON fixtures gained `restricted`, `🧪️tests/🧫️fixtures/🖱️hand-selection`.
- `✏️editor/`: `🕹️interaction`, `✋️hand`, `🌊️propagation`, `📌️panels/{🗿️artifact,🔍️inspection}`, `🎭️modes/✏️edit/🪟️windows/{🖼️input,🧩️output,🧩️output/🧮️board,🧩️output/🎚️config}`, `🛠️tools/🌡️fill` (and its schema), `🫧️transient`, `👁️set-solve` (schema and fixtures), `🎮️commands/📌️pin-solution`, `🎛️command-and-action-bridge`, `🧵️retained-commands`, `📝️artifact-editor`, `🦀️.rs`, `📦️packages/🦀️rust/🪞️mirror`, tests.
- `🔨️modules/🏠️host/💡️inferences`, `📦️packages/🟦️typescript/📜️script.ts`.
- Outside the artifact folder: `✏️s/🔌️plugins/🀄️wfc/🧪️tests/🧫️bitmap-output-actions/🔣️.json` (public action list).

## Open

- Compile, `cargo test`, TypeScript tests.
- No independent fixture yet for colour shares and blends.
- `repo` component build and browser acceptance belong to the coordinator.

## Applied before the queued full run (2026-12-22, about 22:50)

- Text audit: all 46 replacements and two more "Ergebnis behalten" labels (`bitmap-texts.patch`).
- Loading an example is one undoable batch from any document, the untouched default included; restrictions no longer survive a switch (`bitmap-example-undo.patch`).
- Large documents (`bitmap-incremental-ticks.patch` plus the fixtures beside the tests):
  - the board is updated only for the pixels `drain_changed` reports; a tick carries only those as packed records, split into parts of at most 65,536 bytes; the run settles with the last part;
  - the finished result is sent in several `commit-fill-solve` parts when it exceeds one message, joined per app instance;
  - a search that runs out of backtracks or attempts completes with a danger step and keeps the decided pixels; pixels outside a partial collapse stay open;
  - headless fuel and stock follow output cells times the pattern bound;
  - the stop reasons carry the contract's English and German texts.
- Outside the folder: `🧪️tests/🧫️bitmap-fill-publication` still lists the 512×512 row as refused. The publication test now reads its own cases in the fill tool's `🧪️tests/🧫️fixtures/📨️publication`; the output contract test still uses the shared file for its contradiction row only.
- TypeScript suites: hand 17, propagation 5, SQLite 9, text snapshot 28, headless budgets 1, fill ticks 2, all passing. None of the Rust changes has been compiled or tested yet.
- Open: a headless runner failure is not yet mapped through `headless_refusal`; no UI surface resumes a checkpoint; `rustfmt` is not installed for this toolchain, so the new Rust was not even parse-checked.

## Two open points (2026-12-22, about 22:55)

- Headless stops: `headless_notice` (host inference module) keeps a job's own `wfc.` code and maps a runner message through `headless_refusal` to `wfc.bitmap.solve.{budget-exhausted,deadline-exceeded,host-refused}`, each with the contract's English and German notice. Cases in `🧫️refusals`, read by Rust and by the TypeScript oracle. The bitmap headless adapter is compiled for tests only, so no production path calls the mapping yet.
- Resume: nothing added. The interactive fill run writes no checkpoint. Pause keeps the framework panel's Resume. A run that stops on a budget keeps its decided pixels as the preview; Keep Result (Shift+K) pins them and the next Fill continues from the pins (hand cases with partial previews, read by Rust and TypeScript). Cancel keeps nothing and a reload drops the preview, which is local and ephemeral.
- The new Rust was read against the real types (`ToolRunId`, `ToolRunStepKind`, `AppOperationContext::app_instance_id`, the engine's re-exports); no compiler has seen it.

## Faults shared with grid3d, checked while the test run waited (2026-12-23)

- `check --workspace --all-targets --keep-going` is clean (exit 0, no errors).
- `change-solver` schema: added `x-semio-ui.label` on `solver` ("Solver"/"Löser") and `restart` ("Restart"/"Neustart"), after the check. The other unlabelled properties are fields of list rows (`pins[]`, `cells[]`, `allowed[]`), which were not reported.
- `fixture_text!`: the new tests use `include_str!` relative to the test file, which the check compiled; none use `fixture_text!`.
- Artifact and inspection panels build every section with `window_section` / `window_section_or_placeholder`.
- Payload law for `restrict-pixels`: generated by the mutation derive, so it runs with the queued full test run; not yet seen passing.

## First full Rust run and the fixes that followed (2026-12-23)

Run `test --workspace --no-fail-fast`: 380 passed, 37 failed, 1 ignored.

Fixed, awaiting a new run:

- `change-solver` fixtures: wrong `fixture_text!` paths.
- `restrict-pixels` was missing from the mutation vocabulary (mount contract, variant list).
- Pixels are canonical base64 since the framework change: SQLite, text snapshot and retained diff tests.
- Retained diff: the solver is plain data and is copied, not prepared as a retained field (it exceeded the capacity limit).
- Example DSL assets carry the empty `restricted` block.
- `canvasPointerDown`/`canvasPointerUp` are mutations (they emit operations); the keep-preview test dispatches a command.
- Fill: a tick that finishes before any board sync sizes the board first, so the published solve has all pixels.
- Genesis tests print the pair with `artifact_app_genesis_pair` instead of a stale base64 literal, and moved to `🔨️modules/🏠️host/💡️inferences/🧪️tests/🌱️genesis` in the artifact crate (dev-dependency on the engine oracle added).
- Checkpoint test closes the engine job instead of asking the shared driver to cancel it (the job may still hold a preview).
- Tests only: window stamps of empty sections, retired UI trees, meta layers.

TypeScript after these changes: mount-contract, text snapshot, SQLite, fill and propagation files passed; the `mount-contract` feature case failed while the framework did not compile (rerun pending).

Blocked on two framework errors (reported to the coordinator): `ArgPresentation` imported under `cfg(test)` only in manifest app-surface; `ArtifactCodec` initializers without `original_query`.

## Switch to the new inference interface (2026-12-23)

- From g1-m14: host inference, route, route tests (with `stamps.json` removed, its composition cases no longer exist) and the viewer's declared-action law. The request holds `snapshot` (headless job) and `checkpoint`; the host binds the snapshot pack as `document:pack`, and the route now projects restrictions too.
- Kept ours: the newer unit tests (contract and no-snapshot tests taken over). The genesis tests decode the head pack of the pair the SDK prints instead of a pinned base64 literal.
- Added the missing `restrict-pixels` `🚧️narrows` Rust test (its fixtures already existed) and its mount.
- Verification: short check queued; no tests run since the switch.
- The hand-written cold route is gone: `BitmapInferenceJob` implements `RetainedInferenceJob` and is published with `retained_job_inference_service`, which gives seed override, partial results with `solved`/`total`, and checkpoints. A partial result is `BitmapInferencePartial` (commit shape plus the `decided` mask, now in the schema leaf and TypeScript type). Service tests: admission with pins, restrictions, seed and checkpoint; decided pixels and counts; unreadable pack; the registered service over the pinned artifact.

## Packed pin and restriction edits (2026-12-23)

`restore-pins` and `restrict-pixels` carry an output rectangle with one packed word per pixel (byte words, two bytes only when a value does not fit) instead of pixel lists, so a select-all at 512×512 stays under 983,040 bytes of operations. Both name only addressed pixels; their inverses (and `pin-solution`'s and `resize-output`'s) name only what changed. Hand verbs and the pin-solution command publish these.

Not yet compiled or run in Rust. TypeScript hand and schema suites pass (20/20 each), the Python oracle reports 0 failures (Pillow sample-carrier check stubbed). `repo test-file` on the mount-contract case failed with 4 scenarios passed and no readable cause. Open: retained turn budgets at 512×512 are untested.

## Undo and merging with several users (2026-12-23, supersedes the open points above)

- Packed operations skip stale pixels (outside a smaller output, colour gone, colour excluded), apply the rest and warn once with `mutation.partial` and the number; `Fatal` only for an invalid payload. All-stale edits also warn and change nothing (as wfc3d does), they are not `Fatal`.
- `restrict-pixels` releases the pins its sets exclude itself (`mutation.cascade`); its inverse restores restrictions, then pins. The hand verb writes one operation.
- Commands refuse addressed pixels outside the output with `wfc.bitmap.cells.outside` (en/de, count).
- Checked: TypeScript hand and schema suites 20/20 each; Python oracle 20 vectors, 12 batch, 15 solver, 69 retained cases, 0 failures (Pillow carrier check stubbed).
- Not checked: nothing of this is compiled or run in Rust; after the last full run, run the mount-contract feature case.

## Replica convergence (2026-12-23, final round)

- `pin-pixel`, `unpin-pixel`, `restore-pins`, `restrict-pixels` and `pin-solution` never end in `Error`/`Fatal` on a stale target: no-op or partial apply with `Warning` `mutation.partial` and the count; `Fatal` only for an invalid payload. `pin-pixel` now also skips a colour a restriction excludes.
- `pin-solution` merges into the current pins: a payload is valid when it lists a rectangle from the origin in row-major order, so a solution replayed after a resize applies where it still fits.
- Added `undo_keeps_replicas_converged_beside_another_users_pin` (dependent and independent pair) with the shared law.
- TypeScript 20/20 and 20/20; Python oracle 20 vectors, 12 batch, 15 solver, 73 retained cases, 0 failures (Pillow stubbed). No Rust compiled or run.

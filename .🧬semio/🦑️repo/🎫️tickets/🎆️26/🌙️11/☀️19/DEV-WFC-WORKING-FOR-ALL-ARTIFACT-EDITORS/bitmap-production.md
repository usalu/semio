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

## Import and export, merged with g1-m21 (24 December)

- Their half of `exportMedia`, `loadMediaRequest` and `importMediaFile` is merged by hand into bitmap's files; our pin, restriction and multi-user work is unchanged. An import is one batch of ordinary mutations, so one undo step.
- Exporting a picture or drawing without a complete current solve now has its own notice `wfc.bitmap.media.unsolved` (English and German) instead of the pinning notice.
- SVG export names the format as `semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat` (the export crate's import is private).
- The editor test `every_declared_action_bridges_to_the_command_it_names` takes required choices from the command declaration (first option).
- Dependency added by the coordinator for the `🚪️io/🌉️hubs` test: `png = "0.18"` in the editor package's `[dev-dependencies]` and its entry in `Cargo.lock` (live and `tree2`).
- Runs use the second frozen copy: `WFC_TREE=tree2` before `wfc-frozen.sh`. No Rust test of the merged state has run yet.

## Full run on the merged tree (24 December, run 20261224T031523799Z-81244-wrejly)

459 tests in 24 programs: 454 passed, 4 failed, 1 ignored. `lost-tests.py`: one name is gone, `mutations::tests::applying_a_refused_mutation_leaves_the_document_untouched`; its place is taken by `a_stale_target_warns_and_leaves_the_document_untouched` (a stale target now warns instead of refusing).

| Failed test | Cause | State after the run |
| --- | --- | --- |
| `restrict_pixels …inverse_diffs_sum_to_the_negative_diff` | **Product fault.** An inverse list is applied back to front. The restriction inverse listed the restriction first, so the released pin was restored while the restriction still refused it: undo lost the pin. | Cold and retained inverse list the pins first. Not yet run. |
| `a_picture_import_is_one_undoable_mutation_batch` | Test fault: it applied each step's inverse list front to back, so the cropped strips were written into the still-small input. The other test loops of the same shape (hand, set-active-example, store fixture, restriction leaf) are corrected too. | Not yet run. |
| `keeping_a_preview_…`, case `fresh` | Stale fixture: keeping a preview returns `RestorePins` naming only the changed pixels, which does not overwrite other people's pins. | Fixture corrected. Not yet run. |
| `genesis::a_whole_solve_grant_…` | The engine materialises and publishes the terminal checkpoint even without intermediate publications; one 16 KiB page per turn. | Reported to the coordinator; engine unchanged here. |

Also applied: `bitmap-loss-notice-data.patch` and `bitmap-import-reasons.patch` (every refusal and loss is a bilingual notice with data). Not yet compiled.

### Correction on the restriction failure

The contract (rule of 23 December, 20:15) says undo and redo never apply inverses: they replay the log without the reverted edit. Inverses serve receipts and size limits. The wrong order therefore broke the inverse law and whatever applies a stored inverse, but the editor's own undo would not have lost the pin. The earlier table row says more than that.

### Restriction inverses of the other editors (read only)

| Editor | Affected | Evidence (under `🧬️mutations/`) |
| --- | --- | --- |
| wfc2d | no | `🚧️restrict-slot/↩️inverse/🦀️.rs:17` and `🧱️set-slot-restrictions/↩️inverse/🦀️.rs:25` list pins, then restrictions |
| wfc3d | no | the same two files, lines 17 and 25 |
| grid2d | no | no restriction releases a pin: `📌️pin-cell` skips an excluded tile, `🖐️assign-cells/↩️inverse/🦀️.rs:26` restores pin and restriction in one step |
| grid3d | no | `🎚️restrict-cell/🔺️diff/🦀️.rs:25` skips a cell pinned to an excluded tile, so nothing is released |

### Keeping a preview beside another person's pin

`RestorePins::solution` (`🧬️mutations/↩️restore-pins/🦀️.rs:39`) writes `PIXEL_KEEP` for every pixel already pinned to the solved colour, and the diff skips it (`…/🔺️diff/🦀️.rs:10`). The edit never unpins. A foreign pin is replaced only on a pixel the keep itself writes, and then only when it is earlier in the log. Undo replays without the keep, so the foreign pin stays. New cases `foreignCases` in `📌️pin-solution/🧪️tests/🧫️preview/🔣️.json`, test `a_foreign_pin_inside_the_kept_rectangle_obeys_the_language_neutral_cases` (command, undo, redo). Not yet run.

## Full run after the restriction fix (24 December, `20261224T071313588Z-63951-cxflos`)

461 passed, 1 failed, 1 ignored (463 tests, 24 programs). The import, export and hub tests passed. The genesis law passed (ceiling 48 crossings); its per-stage counts were not printed.

- Compile stop before it (`…5415-fbis99`): `🚪️io/🦀️.rs` held `pub mod hubs` and `rows.extend(hubs::entries())` twice after a change at 07:04:05 from another machine. The second copy is removed. The 05:15 run had already passed `both_rows_are_registered`, so the conversions were registered before that change. No other file of this artifact changed with it.
- Failure: `restrict_pixels … inverse_diffs_sum_to_the_negative_diff`. `restore-pins` and `pin-solution` wrote their diff as "remove every pin, insert every pin", so the inverse diffs could not sum to the exact reverse. The document itself was restored correctly.
- Fix, not yet compiled: the direct diff and the retained applier name only the pins that change; the two committed diffs were recomputed from their before and after snapshots.
- Added, not yet run: `the_io_declaration_registers_exactly_the_declared_conversions`; the genesis law now prints its crossings per stage.
- `lost-tests.py`: one absent name, superseded (see above).

### Review of the narrower pin diffs (by reading, nothing run)

- The merged document is unchanged: pins are merged in log order as before.
- Pin order is not enforced on import. On unordered pins the narrow diff could have duplicated a pin, so it now rewrites them as a whole there.
- Added, not yet run: a mixed pin batch case, a minimal-rows assertion over all batch cases, three foreign pins between `restrict-pixels` and its stored inverse, and a row-level check in the Python oracle.
- A foreign re-pin on a pixel the restriction itself released is overwritten by the stored inverse; that pixel is the command's own target.
- The retained applier also assumes ordered pins (it did before this change).

## Final full run (24 December, `20261224T080137254Z-35222-4oumvr`)

- `test --workspace --no-fail-fast -- --show-output`: 464 passed, 0 failed, 1 ignored (465 tests, 24 programs), exit code 0. This supersedes every "not yet compiled" and "not yet run" above.
- Genesis law: 21 crossings (ceiling 48): Sample 5, Solve 6, EncodeCommit 9, Complete 1.
- Includes the narrower pin diffs, the batch cases, the foreign pins between an edit and its inverse, keep-preview beside foreign pins, and `the_io_declaration_registers_exactly_the_declared_conversions`.
- Python oracle: 20 committed vectors (with the row-level diff check), 13 pin batch cases, 15 solver cases, 73 retained cases, 0 failures. Pillow is not installed and was stubbed, so its sample carrier comparison did not run; `jsonschema` is not installed either.
- `lost-tests.py`: one absent name, superseded (see above).

Open: the `🧩️mount-contract` feature case has not been rerun since it failed with an unknown cause; TypeScript tests were not rerun after the pin changes; retained turn budgets at 512×512 are untested.

## After the green run: three open points (written, not yet compiled)

### 1. Pin order
- `ordered_pins` / `ordered_restrictions` (snapshot schema) sort on decode and on every import carrier (DSL, native record, SQLite) and refuse a repeated pixel (`wfc.bitmap.import.repeated`, English and German).
- The fallback in the `restore-pins` diff is gone.
- Cases: `🚪️io/🔀️exchange/🧫️fixtures/🧭️pixel-order.json`, checked by the Rust tests (not yet run) and the Python oracle (run: 0 failures).

### 2. Mutation diagnostics
- All sentences live in `🧬️schema/📸️snapshot/🗣️messages/🦀️.rs`, English then German in one string (`English / Deutsch`). `MutationMessage` has one text field, and the shell shows it verbatim after its own translated code label (conflicts panel, merge notice, event feed), so a per-reader language is not possible inside a plugin.
- Direct diffs, retained applier, solver refusals and the two window configs and solve transient read the table.
- Case: `🧬️mutations/🧪️tests/🧫️messages/🔣️.json` (not yet run).
- Same gap elsewhere: grid2d diagnostics are English only, wfc2d and wfc3d almost all English only; grid3d already puts both languages in one string.

### 3. TypeScript
8 files, 87 tests, 0 failures (`repo test-file`, run `20261224T090227227Z-59892-phs5ki`). The `mount-contract` feature case runs with the Rust run.

## What a person notices at the limits (read from the code, not tried in a browser)

| Limit | Effect | Says so? |
| --- | --- | --- |
| Output edge up to 512 is accepted by resize; a solve takes at most 65,536 pixels (256 × 256) | 257 × 256 up to 512 × 512 resize fine, pins and restrictions work by hand, Solve refuses with "too large or empty to solve" | Only at Solve, not at resize, and without naming 65,536 |
| Input sample up to 512 per edge; a solve takes at most 65,536 cells | same refusal | same |
| More than 16,384 output pixels (128 × 128) | while solving, open pixels stay empty: no blend colour, stripes, candidate counts, wave or backtrack marks; decided pixels still appear | No, silently |
| More than 1,024 open pixels | candidate numbers hidden | No |
| Selection over 4,096 pixels | inspector's merged facts cover only the first 4,096 | Not checked in the interface |
| Selection over 256 sample pixels | linked-pixel highlight off | No |

**Possible freeze (not measured):** outside a run the output window and the inspector compute candidates synchronously (`bitmap_propagation` loops to the end, no progress, no cancel), memoized per revision. Up to 65,536 pixels with up to 4,096 patterns this can stall each edit; above that it is refused and nothing is drawn over the pixels, silently.

**Untested:** retained turn budgets for edits on 262,144 pixels (pin or restrict all, cropping resize).

## Mounted fill run (written, not yet compiled or run)

`✏️editor/🧪️tests/🔬️unit/🦀️.rs`, region `MountedRun`, on the grid2d harness pattern. Six cases: successive intermediate pictures with nothing retained; pause stands still and resume equals the uninterrupted result; each step is exactly one visible step in window and inspector; cancel retains nothing and the next run starts; a document change stops the old run being painted; a pixel pinned during a pause is respected after resume.

Product fix found while writing: the output window and inspector kept showing a cancelled run while it was still `aborting`. `live_fill_run` and `live_fill_payload` now exclude that state.

The pin case takes its colour from another seed's solution, so a solution with the pin is known to exist. Manual collapse during a pause relies on the framework's `rebase: Restart`.

## Shown state and command state (after wfc3d's finding; not compiled or run)

Found in bitmap:
- **Fold one tick ahead**, as in wfc3d: folded at publication, read by the window before the framework held that tick.
- **Keep Result ignored the live run.** It read only the retained finished solve, so during a pause it pinned an earlier result or was refused.
- **After a cancel** keep was already correct in its source (the retained solve); the cancelled run's fold now is dropped when its job closes.
- The inspector offered Keep only for a retained result.

Fix: `BitmapFillFolds` holds the newest tick aside until a reader holds its revision or the job publishes past it. Window, inspector and `keep-preview` read that one fold (`assignment` by app instance and document revision). Two mounted cases: keep during a pause pins exactly the shown count, keep after a cancel pins the retained solve. The mounted tests now use one app instance id each.

Review before the chained rerun (by reading): fixed the solve transient (its crate cannot reach the message table, so the sentence is written there), the missing path in `live_assignment`, a closure in the message table without a result type, and the SQLite test fixture that built its pins out of row order.

Mounted tests: window commands (`pin-cells`, `change-seed`, `keep-preview`) now go by command address (`dispatch_fixture_command`), window actions, tool-run actions and `commit-fill-solve` by id. Added: every verb offered by windows, panels and keys is declared, migrated and bridged (a missing argument is the only allowed refusal). Not compiled or run.

## A pixel listed twice (replaces the earlier refusal on every decoder)

- Reading a saved document (pack, DSL, JSON binding, SQLite): the last pin listed for a pixel wins, a colour allowed twice counts once. Never refused.
- Importing a JSON or text file: refused with `wfc.bitmap.import.repeated`, in both languages.
- Open: a saved document read this way gives no warning. The pack, DSL, value and SQLite decoders return a snapshot or a refusal and have no channel for one; it would need a framework change. Today's editor mutations keep one pin per pixel, so only an earlier import can have written such a document.
- Bundled examples and JSON fixtures hold no repeated pixel (scanned).

## Inspector and picture

`live_fill_run`, which the inspector is rendered with, folds the fill tool's tick before the inspector reads, with the same `reached` the output window uses. The inspector test painted colours without a tick, which the job never does (`take`, then `paint`, on the last part); it now delivers the tick.

Run `99011`: the eight mounted run cases passed (package `semio-s-artifact-wfc-bitmap-tests`, `editor::bitmap::tests::*`). The offered-ids case failed on the framework verb `clearSelection`, which it sent through the editor bridge; it now asks the bridge only for the editor's own verbs. Not rerun.

`clearSelection` is a framework-reserved verb (its own reserved job); a click never reaches the editor. The offered-ids case now skips `semio_plugin::app::is_framework_reserved_action_id`, the framework's own list, and dispatches `clearSelection` once. Not rerun.

## Small runs, 24 December

- 8 TypeScript files passed (run of `repo test-file`).
- `mutate-bitmap-1` feature: it failed the case contract (two vectors of a kind shared one scenario id; no `change-solver` rows). Rows now use the catalog's registered scenario ids beside a `kind` column; `change-solver` has both committed vectors. The contract passes. Its outline scenarios are `exhaustive`, which `repo test-file` does not offer, so it reports `not-exercised`; all 40 rows and the 3 order cases passed replayed through the Python adapter's own laws.
- Not run: the Rust adapter of this case, and every Rust change since run `99011`.

## Solve and Collapse Selected during a run (written by reading, not compiled or run)

A rejected tool start only repaints, and a read-only run is admitted per tool and window. So during a live or paused run, Solve did nothing, and Collapse Selected over a Fill run started a second run from the pins alone, dropping what was shown.

- There is one run tool, `fill`. The `collapse` tool and the window config field `collapse_cells` are gone, so the run panel offers no second start beside a run.
- The searching job registers itself (`BitmapFillAsks`). Solve and Collapse Selected leave their request and resume it; without a run they plan what the next one searches. A start from the panel searches every pixel.
- Solve on a full run just continues it. Another selection searches anew inside the same run, with every pixel decided so far held as a pin.
- A contradiction with held pixels reports `kept-contradiction` in the run panel. A request while a cancelled run closes is refused with `wfc.bitmap.solve.closing`.
- A changed document restarts the run, which keeps its request.
- Mounted cases: `solve_and_collapse_selected_during_a_pause_take_over_the_paused_run`, `collapse_selected_runs_the_one_fill_run_and_a_closing_run_says_so`. The second only checks that the closing notice is declared; the aborting state itself has no case.

## Selection mode (written, not compiled or run)

The one selection domain (output pixels, sample pixels, colours) listed `Single` first, which the framework takes as the default, so Select All, rectangles and Collapse Selected held one pixel. `Multiple` is first now. Mounted case: `select_all_holds_every_pixel_and_clicks_replace_or_extend_the_selection`. Shift click adds; command click removes, as on the shell's 2D canvas; both together invert.

## Program build: export without a solve (written, not compiled or run)

The registered picture export called the testkit-only `solve_with_job` (E0425 in the program build). It now writes the pins when they cover every output pixel and refuses with `wfc.bitmap.export.unkept` otherwise; the editor's export still writes the shown solve. Unit test: `the_registered_export_route_writes_only_a_kept_output`.

Scans, run from the repository root: `bitmap-test-only-uses.py` (names declared only under test cfgs, in bitmap, the other non-artifact wfc folders and the framework) and `bitmap-dependency-uses.py` (dev-dependencies named by product files of each bitmap crate). Both are text scans; the remaining hits of the first are same-named product modules and methods. Only a program build proves it.

## Editor export writes what is shown (written, not compiled or run)

A finished retained solve was already written without Keep. A paused or running run and a partial result were not. The export now writes the shown pixels of the unfinished run, else of the retained solve; open pixels are transparent (white where the format has no transparency) and named in `wfc.bitmap.loss.open`. Nothing shown: `wfc.bitmap.export.unsolved`. Only the bare serializer demands pins. Tests: `an_export_writes_what_is_shown_without_keep` (mounted), `an_export_before_any_solve_is_refused` (media unit).

## Run of 2026-12-24: 479 passed, 4 failed (fixed by reading, not rerun)

- Product: neither bitmap window declared the `cell` selection domain, so Escape (`clearSelection`) was refused. Both declare it now, as grid2d's windows do.
- Product: pixels held on a takeover are pinned by colour, which several patterns can satisfy, and the board counted only a single pattern as decided, so shown pixels reopened. Held pixels now stay decided with their colour. The case compares colours too.
- Test: the export case never resumed the paused run; it does now.
- Test: the selection case read the inspector before the host turns that publish the selection; it pumps turns now.

## Select All in the mounted run (2026-12-24, after `bitmap-4`, not compiled or run)

Failure: 16 turns after `select-all-cells` the inspector still says "nothing selected". Cause not established by reading.
Ruled out: the command emits one `Replace` write of 576 pixel ids in domain `cell`; the route declares the interaction
lane; the modes are `[Multiple, Single]`; `next_selection` and `validate_state` keep every id of a flat domain; both
windows declare the domain; no "interaction selection lost" line and no fault page in the log.
Open: whether publishing needs more than 16 turns, or the write is dropped silently. Sibling tests give no comparison:
no green mounted case asserts a large selection (grid3d only reads the offered verbs).
Test change: it waits (bounded, 8192 turns) for each heading and, if it never shows, names notices and the typed-operation
diagnostic. `bitmap-5` therefore either passes (the 16 turns were too few) or says where it stops.

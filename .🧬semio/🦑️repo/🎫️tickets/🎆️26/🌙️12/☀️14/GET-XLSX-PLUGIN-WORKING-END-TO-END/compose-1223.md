# One composed source stage on top of `integration-8`, 2026-12-23

`O` = `/private/tmp/claude-501/s/120007659144/scratchpad/next`. `Z` = `/private/tmp/claude-501/s/738254330466/scratchpad`.
**No Cargo, nothing compiled, no `repo land`, nothing written to the live tree except this note, no source stage changed.** All three
layers are consistent against the live tree and `i8-live` as of about 04:40; live moved several times while they were built (see Rerun).

## Layers

Each layer is a stage of its own (`tree/`, `base/<sha256>`, `stage.json` with bases against the live tree and `deletes`), cumulative.

| Layer | Content | Files | Deletes |
| --- | --- | --- | --- |
| `O/a` | integration-8, speed, multi-user | 1036 | 23 |
| `O/b` | a, atomic-gesture | 1370 | 30 |
| `O/c` | b, native-grid | 1516 | 30 |
| `O/i8` | integration-8 alone (baseline of the name hunt only) | 621 | 1 |

## Rerun

```
sh O/compose.sh [--i8 <stage>] [--layers i8,a,b,c]
/Users/ueli/Documents/semio/.venv/bin/python -I O/locks.py a      # then b, c: compose.sh drops the XLSX lock again
sh O/check.sh a                                                    # b, c: locks, static, lock check, compile rules, limits, hunt
sh O/all.sh                                                        # compose and check everything (about 25 minutes, mostly the hunt)
```

- `--i8` defaults to `O/input/i8`, a snapshot of `.../scratchpad/i8-live` taken at about 04:10. i8-live changed during the work
  (compile fixes and new live merges). For a newer one: `sh O/compose.sh --i8 /private/tmp/claude-501/s/120007659144/scratchpad/i8-live`.
- Live moved several times during the work, so rerun before using a layer. A moved base is merged again.
- Hand resolutions are in `O/resolutions/<stage>/<id>/` (`resolved` plus the three inputs). A changed `mine` is re-merged onto the
  resolution; a changed `theirs` or a merge that fails prints `UNRESOLVED` and writes `O/conflicts/<stage>/<id>/marked`. Resolve with
  `python -I O/res.py <stage> <id> <choice per hunk: m t mt @file>` or `uses.py` (one-line `use a::{..}` rows).
- Manual patches are anchored and idempotent in `O/fixes_a.py`, `fixes_b.py`, `fixes_c.py`; a gone anchor fails the run.
- The scripts and resolutions live only in the session scratchpad. They are not copied into the ticket: resolutions are whole source
  files.

## Conflicts

`id` folders name each one; the table gives the rule used.

| Stage | Files | Resolution |
| --- | --- | --- |
| integration-8 on live | framework `📦️packages/🦀️rust/🦀️.rs` | names merged per `pub use` row |
| speed | `performance/🦀️.rs` | integration-8 moved to the shared allocator tap; speed's live and peak byte counting is now `count_request` plus `release_request` |
| speed | XLSX facade `Cargo.toml` | dev-dependencies of both |
| atomic-gesture | store doubles | live's clone grant plus atomic-gesture's loop bound |
| speed | `wasm-program-exchange` | speed's `host_clock::render_view` on live's current call (live dropped `view_sequence` and `receipt_required` during the work) |
| speed | browser `action-handoff/command` | speed's `withHostClockV1`; live dropped `commit_witness` |
| speed | three XLSX editors, paste | i8's `selected_extent(..)?` plus speed's host context line |
| multi-user | `recalculation/🕰️reading` | **speed's whole file** (release 3e). Multi-user had applied `reading-clock-2.patch`, which speed marks obsolete; `render_reading` is gone |
| multi-user | `recalculation/🦀️.rs` | multi-user's `Calculated` structure, export `local_reading` only |
| multi-user | `line-content`, `line-edit`, `canonical-edit`, `drawings`, `mutations/🦀️.rs`, `cell-edit`, `annotate` | multi-user (leading there) |
| multi-user | windows `main` | multi-user's cell targets and revisions, speed's `circled` argument |
| multi-user | editor `🦀️.rs` | speed's `snapshot_edit_emit_in_view -> Option<Result<..>>` (the trait), both environment and followed find |
| multi-user | `cell-value` context | speed's `XlsxHostContext::at` plus multi-user's `seed`, `authored`, `step_id` |
| multi-user | `commands/lines.rs` | i8's block loop with multi-user's line step id per block |
| multi-user | `clipboard` imports, `drawings/job.rs`, `planning.rs`, dependency laws, mounted-store | both sides |
| atomic-gesture | native sync actor | `flush_outbox` keeps atomic-gesture's queue and batch and asks live's `holds_back(&sent)`; ack handles missing blobs, then transient refusal |
| atomic-gesture | wasm sync actor, hub ack, i18n (en, de, type), re-exports, MCP channel port | both sides; `ResolveConflict` became `DismissConflict` |
| native-grid | windows `main`, `table-formulas`, deferred menus | both sides; `table_shapes` for `table::shapes` |

## Patches applied by script (registrations that no stage carried)

| Layer | Patch |
| --- | --- |
| a | `registration-half2-written.patch`; drawings crate cell-line-id module and `cell-targets` dependency |
| a | `mutations/🦀️.rs`: multi-user had put the new leaf between `#[path]` and `mod recalculation` (rustfmt accepts it, the build would not) |
| a | `array_groups_meeting` re-export restored; `cell_address_in` (removed) in `sheet-index`; `sheet_layout` (replaced) in `cell-format` |
| a | `date_1904_in`, `workbook_sheets_from_xml` made `pub`; dev-dependency `cell-entry` of the XLSX crate; `semio-framework-mutation-diff` of `cell-nodes` |
| a | test callers of `xlsx_cell_vacancy_address`, `node_path`, private leaf modules, missing imports; `planning.rs` leaves ported to line-id payloads |
| a | `performance_laws`: the allocator tap gets the release hook |
| a | member rows of four retired crates without users (`anchor-revision`, `numeric`, `range-cache`, `viewport-index`) and their home-test names |
| a | `multi_user_laws` target removed: it needs `waiting_gestures` of layer b |
| b | that target registered again; interaction revalidation after `ingest_operations`, `tick_backbone` and the archive merge |
| b | root and hub `Cargo.lock` edges of atomic-gesture; the include path of `gesture-admission-laws` (one `../` short) |
| c | `native-grid/tools/register.py` run over the layer, and its XLSX oracle list line |

## Checked

| Check | a | b | c |
| --- | --- | --- | --- |
| rustfmt parses every staged Rust file | yes | yes | yes |
| conflict markers, JSON, TOML, path length | none | none | none |
| manifests: path crates exist, names, members, workspace dependencies | findings below | findings below | findings below |
| XLSX lock: every reachable path crate with every dependency | same 11 gaps as live | same | same |
| root lock, same check | same 8 as live | same | same |
| `compile-rules-check.py` (44 notes) | 0 errors | 0 errors | 0 errors |
| line, file and byte limits (78 of 79 XLSX crates) | none over | none over | none over |
| `hunt.py` | see below | see below | see below |

Python oracles on overlays of layer c: 45 XLSX scripts pass; 3 need command-line arguments and were not run
(`↔️line-edits.py`, `🖥️shown-export/compare.py`, `🖨️print/oracle.py`). Framework: 22 of 23 pass; `🚚️scene-paging` reads its fixture
from stdin and was not fed. No bun or Vitest run.

Manifest and include findings:
- Six crates under the XLSX folder are no workspace members (`destination-work`, `worksheet-read`, `reference-work`,
  `retained-source`, `retained-inverse/remove`, `retained-insert`): taken out on purpose (multi-user H1f), not ported, decision open.
- Files included but absent, all also referenced by the live tree, so another worker's change in flight. a: `wgpu-guest-blob-doors`.
  b and c also: `offline-peer-laws` (hub), `shell-reads` and `merge-policy` fixtures (MCP), `history-load` fixture (replication).

## Name hunt

`integration-8-tools/hunt.py` on each layer, compared with the same hunt on `O/i8` by `O/huntdiff.py` (result in `O/diff-{a,b,c}.txt`).
**No missing name, module or dependency was left that the findings I read would show.** What the diff still lists:

| Section | Listed | What it is |
| --- | --- | --- |
| paths | 136 in c | 129 in the retired, unmounted crates or naming macro-declared types; 7 where the hunt does not see a nested `use` or the crate root's `extern crate` |
| names | about 105 | enum variants and names bound by nested `use`; spot-checked, not all read |
| private | 26 | member names shared by two types (`Range`, `SortRun`, `Summary`); spot-checked |
| traits | 7 to 15 | inherent methods with a trait method's name; spot-checked |

The hunt found real faults that rustfmt had accepted (the misplaced `#[path]`, the lost re-export, `cell_address_in`,
`sheet_layout`, private `date_1904_in`); all are fixed in the layers.

## Doubtful

1. **The sync actor joins two designs that were written apart** (live's image upload, atomic-gesture's queued gestures).
   `flush_outbox` asks `holds_back` about the leading batch only; `resend_after_missing_blobs` requeues and `🫧️actor-blobs` calls
   `flush_outbox`. `🫧️actor-blobs/🦀️.rs` appeared in live during the work. Read and test this path; no law covers both together.
2. The atomic backbone turn does not revalidate the interaction: it has no identity authority.
3. `multi-user/reading` versus speed: speed's later rule was chosen; multi-user laws that expect `render_reading` behaviour would fail.
4. Test files were ported by hand to the new cell addresses (`host-clock` laws, `planning.rs`, `set-cells` tests). Only the name hunt
   looked at them; other speed laws may still use shapes multi-user changed.
5. The proto/graphql/TypeScript mirrors listed by multi-user are checked only as far as `compile-rules-check.py` reads them.
6. Lock files of other workspaces (`✏️s`, `🌎️hub`, plugin workspaces, 182 for the store edges) are not regenerated; `locks.py`
   fails for `✏️s` and hub on an absent live manifest. Only the XLSX lock, and the named root and hub rows, are in the layers.
7. At landing still open (atomic-gesture): app channel version, MCP schema mirror; (native-grid) `🔒️dependencies.json`.

## Only a compiler can show

Types, borrows, trait bounds, macro expansion, exhaustive matches after new enum variants, unused imports and dead code under the
workspace lints, every Rust law, allocation counts and timings. The hunt covers XLSX crates only; framework crates changed by
atomic-gesture and native-grid were merged and parsed, not name-checked.

# `P/final`: features-large, atomic gestures and the native grid (2026-12-23, about 07:10)

`P` = `/private/tmp/claude-501/s/120007659144/scratchpad`. This replaces layers `O/b` and `O/c` above. **Static work only: no
Cargo, nothing compiled, `features-large` and the source stages unchanged.** `P/final`: 1788 files, 30 deletes, every base equal
to live or with its content in `base/` at the last compose.

```
sh P/final-tools/all.sh          # compose and every static check (about 25 minutes, mostly the name hunt); `all.sh fast` without it
sh P/final-tools/compose.sh      # compose only; it rewrites P/final, so run `locks.py final` afterwards (all.sh does)
```

`features-large` was still receiving fixes while this was built, so compose again right before compiling. Fixes belong in
`features-large`, or in `final-tools/fixes_final.py`; anything edited in `P/final` is lost at the next compose. A live file that
moved is merged; where that conflicts and is not a list of names, the stage file stands on its own recorded base (`log.json`,
`pinned-to-stage-base`; none at the last compose). A new conflict prints `UNRESOLVED`; resolve with `res.py`.

## What the composition changes beyond the stages

| Item | Content |
| --- | --- |
| Gesture admission | atomic-gesture's `for_gesture_iter` runs `admit_sync`, so the target-segment limit is checked again; `EditTargetsTooWide` is spoken in en and de |
| `multi_user_laws` | registered again (`fixes_b.py`) |
| Conflict approval kept | carried from `conflict_resolve` discard to `conflict_dismiss`, see the question below (`approval.py`) |
| Upload and queued sending | law `🔄️sync/🖥️native/🧪️tests/🫧️upload-queue`, scenario `🧫️fixtures/🫧️upload-queue`, Python model `🧪️tests/🫧️upload-queue/🐍️.py` |
| Native grid | shapes (`🔷️shape`, fixture and oracle `🔷️shape-outline`), sparklines under the cell text (`✨️sparkline`, checked against the fixture React reads), their accessibility nodes, long press for the context menu |
| Native entry queue | `🧭️cell-grid-rules/📬️entries` and `🎮️session/📬️entries`: one commit open at a time, `enter-cell` with what the cell showed, the next leaves on the shell's answer, a refused entry is marked and dropped with Escape or the button beside the alert; figures send their own context menu hit (`grid.py`). Rust reads the fixture React reads (`📬️grid-entries`) |
| Root `Cargo.lock` | the rows of atomic-gesture, native-grid and features-large's `semio-framework-job-publication` |

## The `flush_outbox` doubt, settled by reading

`🫧️actor-blobs` is in live. `flush_outbox` sends one batch at a time and asks `holds_back` about the leading batch; a held batch
sets `held_back`, `advance_upload` uploads every image queued, releases and calls `flush_outbox` again. A batch refused for missing
blobs goes to the front (`resend_after_missing_blobs`), and `requeue_pending_batches` keeps the order too. Edits behind a held
batch cannot overtake it. No defect found; the law states this and has not run.

## Question to the author of the conflict approval

Should an agent still need a human to dismiss a conflict record? The approval was added for discarding, which drops a change.
`atomic-gesture` removes accept and discard: a record has one verb, Dismiss, which changes no document. The stage was written
against the inline approval and would have removed it (the approval block and `history_call_is_destructive`, `destructive` and
`WhenDestructive` on the capability, `approvalHandle`, the tests and the fixture section, the README sentence, `destructive: true`
on the shell command), because there is nothing left to lose (`refused-gesture-message.md`, `review-atomic-gesture-4.md`).

`P/final` keeps the approval and applies it to `conflict_dismiss` with a `conflictId` (MCP code and texts, capability, input
schema, generated catalogs, shell command `merge.dismissConflict`, tests, fixtures). Nobody has agreed to drop it. If the author
says so, delete `approval.run(tree)` from `fixes_final.py` and resolve what remains as atomic-gesture has it.

Reported to the author's ticket `26/12/22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR`
(`question-conflict-approval-after-atomic-gesture.md`) and as blocker `g1-m11-702`.

## Native grid: what it still lacks against React

| Feature | Native |
| --- | --- |
| Touch layout | no compact layout or overflow tool menu (`📱️compact`); long press is added and untried |
| On-screen keyboard | the grid does not move out from under it |
| Pinch zoom | none in the native shell |
| Entry queue | a confirmation dialog opened by a commit does not hold the queue (React's `asked`); an unchanged answer is not told apart from a committed one; no gate before save, export, undo, clipboard or closing while entries are held, and Undo does not take back a queued entry (React `gridEntriesGateV1`, `takeBack`); a queue whose window is closed is kept in memory and not announced; a table without `enter` writes its next entry only once its editor stands at it |
| Refused entries of other sheets | named one at a time in the alert, not listed |
| Shapes | text does not turn with the shape; `dashDot` is drawn dashed |
| Threaded comments | shown (accent marker, status line, tooltip, accessibility); the thread itself is the app's panel |
| Browser wgpu build | no completion, signature help or selection summary (no query lane) |

## Checked

| Check | Result |
| --- | --- |
| rustfmt, conflict markers, JSON, TOML, manifests | 6 retired crates not members, the serif font crate, 5 missing included files that the live tree also names |
| XLSX and root locks | the gaps of the live tree, no others |
| `compile-rules-check.py` | 0 errors |
| crate limits | **`xlsx-base-pivot` 4099 of 4000 lines**, the same in `features-large` alone; calculation 11022 of 11264 |
| `hunt.py` against `features-large` | 15 lines, all private-member name collisions in the multi-user laws |
| Python oracles | 63 XLSX scripts pass, 5 need arguments or repository fonts; 25 framework scripts pass, `scene-paging` reads stdin |

Only a compiler or a run can show types, borrows and every Rust law; in particular the new native grid code, the upload-queue law,
and that a `Table` scene reaches the touch arm of `🎮️interaction-state`. The build also needs the two overlay-only pins of
`P/pins/overlay-only.txt` (see `merge-features-1223.md`). Still open: the atomic backbone turn does not revalidate the selection;
app channel version, MCP schema mirror and `🔒️dependencies.json` at landing.

## Cost laws of `laws-r3` (read from the code, nothing measured after the change)

| Case (r3, small -> ten or four times the rows) | What walked the sheet | Change in `features-large` | Expected cost |
| --- | --- | --- | --- |
| Column past the data, 1103 -> 110004 work | since a line edit always records its step, the inverse reads the inserted column in every row | `WorksheetView::cells` and `formula_cells` visit no row beyond the used columns | constant |
| Settling without formulas, 95742 -> 917573 allocations | first-use sheet facts and the revision of the whole workbook | no formula: the settle names only what changed, with no revision; the law opens the sheet first | constant after opening |
| Reading one cell, 707 -> 51022 allocations | first-use sheet facts and shared-string facts | none in the product: the first window reads both; the law opens first and bounds the opening | constant; opening linear |
| Committing one cell, 1129 -> 2435 allocations | likely first-use facts of the pages the planner had not passed | the law opens first | constant if the cause is right, unverified |
| Row heights, 1277 -> 21603 work | the law called `geometry()` itself; the grid keeps it by key | the law takes the grid's kept geometry | constant |
| Folds on an unchanged sheet, 29 instead of 0 | `visit` summarizes the nodes of each leaf page it enters, for the array formulas | none | bounded by the pages with arrays, law still fails |
| `parsed_parts` unwrap | `worksheet_index` and `defined_names` return a fresh copy | `defined_name_pages`; the law holds the pages | - |

Not done:
- Opening reads a sheet in one synchronous call, without steps or progress.
- In a workbook with formulas, the first edit after opening still computes the workbook revision and the dependency index in one call.
- `worksheet_index` and `defined_names` copy their list on every call (about 15 callers).
- A chart that hides hidden rows calls `geometry()` for each series on each render (`figures.rs`).

## Since that table (not compiled, nothing measured)

| Change in `features-large` | Expected cost |
| --- | --- |
| `worksheet_index` and `defined_names` hand out the one paged list; `Paged::slice` borrows it while it is one page (about 1000 entries) | no copy per call |
| A chart that hides hidden rows asks `geometry::hidden_lines` for the rows of its series | the rows of the series, no layout rebuild |
| The array formulas of a sheet are kept as a value of its row pages | visited once per edit of the rows; the fold law should drop from 29 (unverified which part of the 29 this is) |
| Law `the_first_edit_after_opening_a_hundred_thousand_cells_with_formulas_...`: opening linear, first edit at most twice the second, at most 50 ms in an optimized build | **expected to fail** in `features-large`: revision and dependency index are built by the first edit |

## Stepped loading: `P/feat-stepped-loading` (second landing)

`XlsxLoading::new(snapshot)` / `advance(snapshot) -> Working { done, total } | Done`, the shape of the stepped recalculation: shared-string
and row facts and row digests 1024 entries a step, then the workbook revision, then the dependency index 1024 rows a step
(`DependencyIndex::begin` / `advance`). Cancelled by dropping it; an edit before the end builds the index whole in that edit.
Laws: `editor/loading/tests` (equals the one-call index, progress, edit before the end, cancel); the first-edit law runs the loading.

Not done: **nothing calls it** (no editor job on opening, no progress display, no cancel button, edits are not queued). The
grid-window manifest gains `xlsx-base-dependencies`, so the XLSX lock lacks that edge. Opening 100,000 cells in the browser is not
measured, so which landing it belongs to is open.

## Outdated values, and what connecting stepped loading needs (not compiled)

- `FORMULATEXT` / `ISFORMULA` readers are stale on every change (`XlsxFormulaReads::texts` files them as open; `unchanged_expr` never
  keeps them). Four review cases, the Python oracle agrees (21 cases).
- `SUM(ANCHORARRAY(B1))` "not listed": the marks law now asks what matters, that the marked state shows every expected cell as
  calculated (a cell already marked counts). No product change; whether that was the cause is unverified.

## Stepped loading, connected (`P/feat-stepped-loading`, not compiled)

No framework change: the app trait's `pending_effects` poll, which every mounted instance gets, arms `Effect::DispatchAction {
action: "load-workbook" }` once per instance and document. The hidden command runs a retained job (`editor/loading/job.rs`) that steps
`XlsxLoading`; its progress (en/de) shows in the existing activity tab with its cancel control; it emits nothing, so it is no undo
step and no log event; it closes with the instance. Workbooks of one step (1024 rows or shared strings) or less arm nothing.

| Way of opening | Reaches the poll because (by reading, not run) |
| --- | --- |
| new workbook | the mounted instance is polled; too small to arm |
| opened file or stored document | the poll is held back while the document loads (`document_blocks_pending_effects`) and runs after |
| document replaced in an open instance (remote load, folder sync) | the arming is keyed by the content's origin (the dependency-index lineage of the workbook part, which edits keep and a load does not): it arms again, and the job of the replaced content ends at its next step |
| role switch | a new instance; only the editor arms, the viewer does not |
| second pane or window | same instance and document: armed once |

**Does a typed command run between two job steps? Yes, by reading** (paths below `framework/products/os/modules/plugin`):

- `reactor/turn/poll-kernel-turn/.rs` lines 84/87 drive command ingress in every turn, before lines 106-111 advance typed operations.
- `instance/typed-operations/publication/stall-witness-and-unit-advance/.rs` line 99 picks the next operation and line 118 drives one
  worker unit of it; `instance/jobs/typed-operations/.rs` lines 111-118 pick round-robin from a cursor over 64 slots.

So the job does not have to yield by itself: it gets one step a turn and an edit is admitted and advanced beside it. Not checked: whether
the job's retained snapshot read delays the edit's publication. An edit before the end builds the dependency index whole inside that
edit (`DependencyIndex::follow` while preparing), reusing the facts and digests already read, without progress of its own.

Laws (none run): `editor/loading/tests` (steps of at most 1024, progress grows, equals the one-call index, edit before the end, cancel,
origins); `editor/tests/mounted-store/loading-job.rs` (asked once per content, again after replacement; no undo step, workbook unchanged);
`typed-at-once.rs` (aafa010367e528522). The stage is rebased onto `features-large` as of now (9 bases equal the present files).

## P/final recomposed (not compiled; type check only)

The 6 shell-host conflicts of `atomic-gesture` are resolved by `P/final-tools/resolve_shellhost.py` (resolutions under
`final-tools/resolutions`): live's changes stay; `resolveConflict` becomes `dismissConflict`; the list of waiting history and the peers
are added to the shell's core result, plus `focusedWaiting` in its destructuring, without which `core` names a value it does not have
(the earlier `P/final` had that error). The discard approval of the gateway (`approval.py`) is untouched.

`typecheck-stage.py` (overlay `P/tsoverlay`, a clone of an idle build overlay resynced from live): 1 new error in a stage file,
`store/tests/rebuilt-echo-set.test.ts` (TS2345, the `atomic-gesture` stage's own test). The other "new" errors are in files the stage
does not contain (they resolve into the live tree and are not caused by it).

Open: live `ShellHost/agent-artifact-route` imports `./guest-calls`, which does not exist in any tree I can see; the write shape of
`dismissConflict` has to land there (asked ad263265d60ebfbde). Rust parts of `P/final` are not compiled.

## Cost laws, `laws-k5` (measured, 40 of 44) and what follows

| Case | Before -> k5 | State |
| --- | --- | --- |
| Reading one cell, 100 / 10000 rows | 51022 -> 193 / 232 | the law now allows the ratio of the row-page tree heights (2 to 3 levels: 289) |
| Settling without formulas, ten times the rows | 917620 -> 4086 / 8689 | shape unknown: the law prints a third size (thirty times); unchanged |
| Committing one cell, 200 / 800 rows | 1129 / 2435 | not explained: both trees have two levels, so this is not depth; the commit path reads the changed rows only by reading; the law prints a third size |
| Folds on an unchanged sheet | 29 -> 1 (expected 0) | likely a list of one node, which keeps no summary by design (`folds` `if self.length < 2`); which list is not determined; unchanged |

## Results silently old beyond the budget (`laws-n2`), by reading

`one_gesture...` at 4000 rows: 4000 inputs changed, 3177 results fit, **none marked**. Cause: the index gives up on a sheet that
changes as a whole, `changes_between` names the whole sheet, and `settle::changed_areas` left out every area over 65536 rows and
sent `Sheets` instead, which names only formulas that spell a sheet name. The receiver therefore marked nothing: 823 old, unmarked
results. Fixed at that place: no area is left out (`MAX_CHANGED_ROWS` removed). Not run.

Open after `laws-n2`/`n1`: `after_every_edit` seed 29 (not diagnosed; the law now prints the edit, what was sent, the marks, the named
dependents and the calculated updates); structural seeds 38 (`RAND()+D1` old), 47 (`D6` marked only by the full run), 70 and 158
(formula without a stored value and without a mark); sheet insertion was never admitted because the law built it without its slot
(generator fault, fixed). Seeds found by running each seed alone: 38, 47, 70, 158 of 0..159.

## Cost of a later edit at 100,000 cells: cause found by measurement (fix not compiled)

Method: `lldb` could not attach or launch (Developer mode is off), so an injected library (`DYLD_INSERT_LIBRARIES`) took stacks of the built program `performance_laws-2f49d698262368b4`, every 20,000th allocation and every 10 ms of CPU time.

Result for the second edit: 336 of 337 allocation samples and 441 of 443 time samples are inside `XlsxDiff::apply` -> `apply_validating_whole` -> `XlsxSnapshot::validate_authority` -> `workbook_from_snapshot`, which reads and types every cell of every sheet (about 17 allocations per cell each time, four times per edit in that build: 67 per cell).

Cause: applying an empty diff. `outdated_results_marking` returns `XlsxDiff::default()` when nothing is to mark (`🫥️outdated/🦀️.rs:245`), `settled` applies it anyway (`🧾️settle/🦀️.rs:137`), and `apply_changed_rows` answers `false` for a diff without parts and line steps (`🔺️diff/⚡️changed-rows/🦀️.rs`), so the whole-workbook path ran (`🔺️diff/🦀️.rs:1571`). An `UpdateFormulaResults` whose values are all unchanged applies an empty diff too.

Fix: `apply` returns at once for an empty diff. Law: the second edit at 100,000 cells makes at most twice the allocations of the second edit at 10,000 cells (`🧪️tests/🔬️performance/typing.rs`).

Not the cause: the dependency index, stored-value comparison, revisions, or the whole-column areas (the measured build is older than that change). The law's workbook has one formula reading the edited cell.

## The two remaining edit costs (in `features-large` for the pass after next; parse-checked, not compiled)

Package diffs (calculation chain, orphan mark): `apply_validating_whole` now runs `validate_package` (paths, content types, relationship owners, workbook part; reads no cell), then `PartRoles::still_hold`: a part that kept its role is checked at its changed rows, a new worksheet alone. The whole-workbook validation runs only when that proves nothing (changed or shrunk string table, unordered sheet, invalid edit), so refusals are unchanged.

Totals: `parsed_cells` (`💡️inferences/📘️workbook/🧊️parsed-rows/🦀️.rs`, new) keeps the parsed values of the cells in a fold over the row pages, so the dependency slice and `inputs_revision` parse only the edited row. Unordered or unreadable sheets and rows without `r` use the old path.

Not done: no page digest and no cached aggregates. The slice still copies every value of a read column into its `before` and `after` maps and the calculation still walks them, so the cost of an edit under a total stays proportional to the column, without the per-cell parsing (about 16 allocations per cell, done twice). The revision still hashes every value (no allocation). A digest must not depend on the page shape, because copies compare revisions; it is worth doing together with cached aggregates, after the gain is measured.

Law: `a_later_edit_under_ten_totals_over_a_long_column_parses_no_cell_again` (10,000 and 100,000 rows, at most one allocation per row on the second edit, totals read back by calamine). It is not the asked "at most twice" bound, which needs cached aggregates. The bound may fail if the calculation itself allocates per cell; the printed `totals` lines show it.

## Comparison laws after the 10:31 build (programs run; fixes in `features-large`, not compiled)

All 160 structural seeds were run one by one with the built program. Failing: 6, 38, 47, 70, 158.

`one_gesture…` (4,000 rows, 4,000 unmarked against 3,177 stored): the law's own starting workbook came from `xlsx_recalculate_now`, which stores 3,177 results and leaves 823 cells without any value. Those are computed where read; nothing is silently old. The law now starts from a workbook that holds all values.

Seeds 6, 70, 158: a formula without any stored value. Display, copy, find, selection summary, rules, figures and export all calculate such cells (`missing_values`/`local_results`). `never_silently_old` now admits them and asserts that this reading, with the same host reading, gives the full calculation's value; the reason is in its docstring.

Seed 38 (`RAND()+D1` holds an old value, no mark) and seed 47 (`SUM(Sales[[#Headers],[b]],B2)` marked by the full run only, step 1): open. The built program prints neither the edit nor, for 38, the sheet. The law now prints both when run with one seed.

`after_every_edit` seed 29 step 14: `D2 = FORMULATEXT(C2)` kept the old text because C2 was not carried (it reads the marked B2) and D2 was dropped as its reader. `readers_of` now leaves out formulas that read only text (`🧾️settle`).

Also: cell lookups no longer rebuild the facts context for every row (`🗣️vocabulary/📇️sheet-facts/🔭️view`). A time sample of the 1,000-row run showed that rebuild in about a third of the samples; the window was approximate, and most samples were in the law's setup recalculation, which the law no longer does.

Open (review by `a29f6806373453bf7`, confirmed by reading): sort and filter take a formula without a stored value as blank (`🧬️schema/🧬️mutations/🗃️data-region/cells.rs:119`). The no-value rule of `never_silently_old` does not cover these two paths.

## Readers of a formula without a current stored result (by reading the source, nothing run)

Sort and filter already carry their decision in the mutation (row order, hidden rows), so only their planning reads had to change. Done in `features-large`, not compiled: they read such cells through `calculated_kinds` (`✏️editor/🗃️data`), `job.rs` refuses a change over the gesture limit (new dependency of data-panels on cell-edit; lock edge needed), and a law sorts and filters 10 and 100,000 unstored formulas.

| Reader | Such a cell |
|---|---|
| Grid window (editor), selection summary, find | calculates |
| Copy, paste special values | calculates |
| Sort, filter, filter value list, reapplying stored criteria | calculates (this change) |
| Conditional formats, rule highlights and decorations on the cell itself | calculates |
| Figures and pictures (chart values) | calculates |
| Print layout, preview, PDF | calculates |
| Pivot source values | calculates |
| CSV/delimited export, XLSX export | calculates |
| SUBTOTAL over hidden rows | calculates (the engine) |
| Read-only viewer window | stored only: shows the formula text |
| Rules that read OTHER cells (conditional-format formulas, validation list from a range) | stored only (rule slice does not calculate), not verified by a test |
| Spill planning of a newly typed array formula (`automatic-spill.rs`) | stored only, not verified |
| Cell kind for alignment and colour (`🎨️cell-appearance`) | stored only |
| Column auto-fit width (`🗺️sheet-view`) | stored only |

"Remove duplicates" does not exist.

## One accessor for the current value of a cell (not compiled)

`current_value(stored, calculated)` in `🧮️recalculation/🕳️missing`, exported from `recalculation`. `calculated` is the cell's entry of `missing_values`, asked once per area and render. Used now for cell colouring and alignment in the editor grid and the viewer window, and for column auto-fit. The viewer's text already showed calculated values (the earlier table was wrong on that row). `a42e8b25231351933` completed rule cells and spill planning with `missing_values`. Law `no_reader_takes_a_stored_result_past_the_accessor` scans the sources; allow list with reasons in `🧪️tests/🧫️fixtures/👁️stored-reads.json`. Two entries are open: `🚪️io/🦀️.rs` and the outline inference still state the stored file. The law matches lines of text, so it can miss a read spelled another way.

## Performance, measured with the 11:00 build (unoptimised)

Second edit at 100,000 cells: 15,860 allocations and 7.7 ms (before: 6,737,604 and about 2.7 s). At 10,000 cells: 17,568.

Committing one cell (1,130 / 2,436 / 7,337 at 200 / 800 / 3,200 rows): the growth is the first count of the shared-string table (`EntryFold`, two allocations per entry, `🔺️diff`), which now borrows the bindings. The rest is the copy of the pages on the path, which stops growing once they are full; the law now compares 800 with 3,200 rows and says why.

Settling without formulas (3,781 / 5,684 / 9,707 at 100 / 1,000 / 3,000 rows): `changes_between` asked for the formula cells of whole sheets, which built every row. `formula_cells` now enters only the pages the facts count a formula in (`🔭️view`).

Both fixes are not compiled; no new numbers yet.

## Stepped loading, export, totals, seeds 38 and 47 (11:00/11:06 builds, unoptimised)

First edit after opening, 100,000 cells: 3,214,914 allocations, 2.5 to 2.9 s (20,001 formulas parsed: the index build). 10,000 cells: 333,696, 0.13 to 0.27 s. Opening: 182,035 allocations; about 0.5 s of CPU by sampling (includes the sampling overhead). No optimised build was measured. Allocations alone put the optimised first edit above 50 ms, so by the rule `P/feat-stepped-loading` joins the first landing.

Totals law (ten totals over one column): second edit 26,883 allocations at 10,000 rows, 75,165 at 100,000 (2.8 times; it passes its bound of one per row, not a factor of two).

`🚪️io/🦀️.rs` builds workbooks (a writer) and the outline counts cells and sheet names; neither shows a value. CSV export merges the calculated values (`📑️delimited`), print and PDF do too. The allow list now says so.

Seeds 38 and 47: NOT fixed. Seen with a tracer: both runs complete (sliced for the index, whole for the reference), no refused calculation. 38: deleting a row of the sheet leaves `D2 = RAND()+D1` with the value of the previous step, unmarked, in both runs; `xlsx_recalculate_now` draws anew. A volatile value must change or be marked, so the edit path is wrong; where it drops the cell is not found. 47: after deleting row 4, only the reference marks `D6 = SUM(Sales[[#Headers],[b]],B2)`; its value does not change. Which is right is not decided.

## Stepped loading merged; first edit sampled (11:00 build)

`P/feat-stepped-loading` is merged into `features-large` (three-way merge without conflicts, parse-checked, not compiled). New lock edge grid-window -> dependencies.

First edit at 100,000 cells, allocation samples every 2,000th: 93% were in `ParsedFold`. This was my parsed-row cache: it folded the whole `sheetData` on first use, so reading one row parsed every value. It now parses only the rows asked for (`fold_range` over `WorksheetView::row_range`); full pages are still cached. A cell that holds one number or string index is parsed without building a string, and bindings are borrowed. Not compiled; the gain is not measured.

Totals: second edit under ten totals over 100,000 rows takes about 600 samples of 10 ms CPU (about 6 s unoptimised, with sampling overhead): 64% evaluating the formulas, 22% `inputs_revision`. It will not be interactive in an optimised build without cached aggregates.

## Column vectors for totals (`P/feat-column-totals`: kernel built and tested alone, NOT wired)

`💡️inferences/📘️workbook/🧱️column-vectors`: per run of rows and column the rows, values (f64) and kinds (number, text, boolean, error, formula without value); `fold_numbers` reads an area row by row and left to right and stops at the first error or unknown cell; the digest is a sum over cells of a per-cell hash times a power of the row, so it does not depend on how rows are split into runs and is counted from the area's first row. Tested with `rustc --test` on the module alone: 1,000 random areas, fold bit for bit equal to a plain read (-0, 1e16, errors, unknown cells), digest equal for different splits and row shifts. Optimised, 100,000 cells: sum 0.14 ms, digest 26 us.

Still to do, in this order, each needing compile runs:
1. Fill the runs from a fold over the row pages (beside `parsed_rows`); texts and errors keep their string index or text for the callers that need it.
2. The evaluator takes a column source: `fold_numbers` for SUM, AVERAGE, COUNT, MIN, MAX, PRODUCT, VAR/STDEV and SUBTOTAL (hidden-row mask); the criteria functions and SUMPRODUCT walk the same runs.
3. The dependency slice stops loading areas that only such calls read; `before`/`after` comparison of those areas becomes a digest comparison.
4. `inputs_revision` takes the digests (changes the revision text: its fixtures change with it).
5. Laws on the whole evaluator: identical bits over 1,000 random columns; second edit under ten totals at 100,000 rows with allocations independent of the rows.
Step 3 is the risky one: array stability, read tracking and the unchanged-cache check all read the slice.

## Totals wired (`P/feat-column-totals` over `features-large`, NOT compiled)

Simpler than the plan above, and without the evaluator: the parsed rows are already page-cached and in reading order, so no separate vectors (the kernel module is dropped). `DependencyIndex::take_totals` (`🕸️dependencies/➗️totals`) takes a formula out of the closure before the slice is loaded and computes it from `parsed_cells`; the slice then loads nothing of the column. Covered: `SUM`, `AVERAGE`, `MIN`, `MAX` with exactly one plain area on one sheet, with no formula or array inside the area and no formula of the closure reading the total; nothing when names, sheets or arrays moved, the workbook iterates, or some formula of the closure reads at evaluation. Everything else takes the evaluator, which also remains the whole-workbook reference of all comparisons.

Not covered yet: `COUNT`, `COUNTA`, `PRODUCT`, `VAR`/`STDEV`, `SUMPRODUCT`, the criteria functions, `SUBTOTAL`, several areas, and totals over columns that contain formulas. `inputs_revision` still hashes every value (no allocation per value).

Laws: `totals_from_the_parsed_rows_equal_the_evaluator_bit_for_bit` (1,000 random columns) and `a_later_edit_under_plain_totals_allocates_independently_of_the_rows`.

Extension 1, areas that contain formulas (same stage, not compiled): the total is taken out of the closure before the slice and computed after the other formulas, taking their new results over the stored ones. A formula in the area without a current stored result must be in the closure, else the total stays with the evaluator; an unverified one sends the round to the whole-workbook path. `inputs_revision` no longer copies formula values (`Stored::visit`). Law: `an_input_under_a_total_of_products_allocates_independently_of_the_rows` (5,000 and 50,000 rows of B*C under one SUM, value compared bit for bit). The closure-formula check still walks the area's keys on each edit (no allocation). Files with results missing beyond the gesture budget take the evaluator.

## Gesture writing thousands of inputs hung (sampled on the 11:29 build; fixed, not compiled)

At 4,000 rows 74% of the samples were in `nearest_first` (`🧾️settle`): to order the results that fit the budget it compared every result cell with every changed area, and looked the sheet's part path up (a string clone) for each pair. Now the areas are grouped by part and sorted by first row (`ChangedAreas`). A paste or fill of a few thousand cells took this path. The 1,000-row run also takes 17 s unoptimised in this build (linear work: folds and cell lookups), and the built law still has a debug loop up to 16,000 rows that the stage does not have.

Next for the thousands-of-inputs gesture (targets: 4,000 inputs with 4,000 dependents under 2 s unoptimised and 200 ms optimised; paste of 10,000 plain values under 100 ms optimised; counts linear in touched cells): sample again on the build that has the `nearest_first` fix, then remove the next causes by share. One already removed from the 1,000-row samples (24% `FactsContext::new`): the row facts fold built a context per row (`📇️sheet-facts`), now borrowed; not compiled. Candidates not yet verified: one ordered walk over the sorted cells instead of a root lookup per cell, one batch for the cell writes.

Sampled on the 11:58 program (677 samples of 10 ms for the 1,000-row case, 14.7 s unoptimised, without the settle and sheet-facts changes): `dependent_results` 74%. The largest single cause is the row-facts context built on every row visited by a row lookup (`FactsContext::new` with its hashing, about 25% of all samples), reached from `seek_row` in `inputs_revision`, `stored`, `is_formulas` and cell lookups; the pending change in `📇️sheet-facts` removes it. Then: `split_results` 22% (replays each chunk), cell-address lookups 13%. Re-sample after that change is built before adding a batched walk.

Causes two and three changed (parse-checked, not compiled). `split_results` no longer replays each chunk through `applied_results` (which looks every result up again): the first chunk is settled with the areas the receiver will read, later ones only store their values, and the state is kept from one chunk to the next. Result addresses of a chunk come from one `xlsx_cell_addresses` call per sheet (`🧭️cell-address/🎯️targets`): one sheet view and line index, and one ordered walk where the cells fill their bounding box.

## Editor laws hung closing the instance (sampled on the 12:01 program; fixed, not compiled)

97% of the samples were in the instance close (`shard_close_instance`). Cause, by reading: the loading job remembered which content it had asked for with a `Weak` reference to the dependency index on the workbook lineage (`XlsxOrigin`). The lineage release needs `Arc::get_mut` (`📰️xml .../🎰️slots`), which fails while any weak reference exists, so the release step freed nothing forever. It was taken for every workbook, small ones included; no job was asked for. `XlsxOrigin` is now a number kept on a small lineage value of its own and holds no reference. Not confirmed by a run.

## What the shell starts after an import (by reading, not measured)

In order, from `ShellHost/⚡️host-effects` and `📥️document-load-effects`:

1. The guest answers the import with `LoadDocument { pack, spr }`. `PluginRuntime/🪟️retained-ui-patch` turns both byte blocks into JavaScript number arrays (`Array.from`), which `applyLoadDocumentEffect` turns back into bytes. About 3 MB of pack at 100,000 cells goes through a 3 million element array. Fix: keep `Uint8Array` in the effect type.
2. `loadDocumentArchive` sends the pack back into the guest, which decodes the whole document a second time and prepares rows and sheet facts in steps. Required while the shell owns document replacement; skipping it needs the guest to install the document it decoded itself (a design decision).
3. `persistence.published()` for a selected file (archive write). It does not have to block the grid and can wait for idle.
4. `refreshHistorySnapshot`.
5. `loadDocument` counts as rewriting guest render inputs, so the next UI refresh is the widest one (all windows, panels, utilities, measures, tools).
6. A second component instance for the first inbound call (`<plugin>#request`), if that is the 8.3 s activation: waiting for the browser log.

## Layout reads

The cell grid calls `getBoundingClientRect` only for the compact keyboard scroll and the context menu. `WindowContentDeadLine` read layout on every DOM change anywhere in a window body; in features-large it now ignores content inside the scroller and reads at most once per frame (law `dead-line.test.tsx`, passes under vitest with the staged files). The browser profile has to confirm which caller cost 297 ms.

## Long chains, native debug (performance_laws built 12:00, `benchmark_generated_workbooks` on generated chain workbooks)

`typing-recalculate`, editing the middle cell (half the chain depends on it): forward chain 512 rows 1.05 s, 1,024 2.6 s, 2,048 4.8 s, 4,096 14.8 s (13.4 M allocations); backward 4,096 5.2 s; 10,000 readers of one cell 15.8 s. Open, save and applying the edit stay between 1 ms and 1.3 s; the cost is planning.

Sampled (forward 1,024): 229 of 362 samples in `cache_is_unchanged` -> `unchanged_cell` -> `parse_formula`. The unchanged check walks at most 128 cells deep, gives up, records nothing, and the next cell walks again: about 128 parses per formula. Fixed in features-large: the cell the walk stopped at is decided first, then the waiting one again (about two parses per formula). Law `a_changed_chain_is_recalculated_in_linear_work` (forward, backward, fan). Not measured after the fix. The other third (diffs, marking and result batches: `UpdateFormulaResults` of at most 196,608 bytes, about 860 results each) is not yet broken down.

## One formula entry, Enter to shown value (by reading; turn counts not measured)

1. Cell grid queues the entry; one commit is open at a time and the next waits until the publication moved on.
2. Intent to action to command ingress (`🚚️handle-turn-drive`): one turn per command page (a cell write is one page), then continuation turns until `command-complete`.
3. Between continuations: a macrotask yield while the guest answers `more-work`; otherwise a sleep of 25 ms doubling to 250 ms (`COMMAND_CONTINUATION_PAUSE_MS`).
4. `settleAcknowledgedPluginTurns`: further turns until patch receipts and typed pages are acknowledged.
5. `drainTypedOperations` (store publication) if the last turn still says `more-work`.

Fixed waits on the path: the 25 to 250 ms backoff above and `PLUGIN_INSTANCE_BUSY_BACKOFF_MS` 25; `GRID_ANSWER_POLL_MS` 200 only for an unconfirmed commit; no debounce or throttle in the grid's commit path.

Trace marks in features-large, only with `?semio-guest-trace=1` or `globalThis.__semioGuestTrace = true`: `semio.grid.commit`, `semio.command.start`, `semio.command.turn` (kind, ms, status, ingress, effects, patches), `semio.command.wait` (ms, status), `semio.command.settled`, `semio.grid.answer`, `semio.grid.painted`. The guest trace itself records while the switch is on, so read durations relative to each other.

## Page turns after one edit (19:05, by reading; not yet measured)

- A `page` turn mark is a command ingress page (4,096 bytes of a shell command, `createShardCommandIngressPages`), offered one per turn and awaited in turn (`PluginRuntime/🚚️handle-turn-drive`). It is not a UI page. 69 page turns are 69 pages over all commands of the measured window, up to about 280 KB sent to the guest, unless they are many one-page commands.
- A UI refresh is one request with a `surface-visible` event for every window, panel and reserved section (`🖼️surface-refresh` `uiRefreshSurfaceEvents`); an unchanged surface is answered by its hash only. Refresh turns carry no mark, so their time is inside the unexplained 180 ms.
- Unverified suspect for a 280 KB command: the paged `setContributions` run (about 250,000 characters), which should be sent only when the manifest set changes.
- Next: per-mark detail from the queued browser run (`🗑️generated/pane/marks-1000/formula-commit.json`); `semio.command.start` now also records `bytes`.

## First surface-visible peak (interim, by reading; spot not named)

- Measured (`xlsx-work/logs/205-memory-browser.log`): +24.0 MiB at 10,000 cells, +80.2 MiB at 30,000; live afterwards 19.4 and 28.0 MiB. Growth counts only new pages: 88.8 MiB were already free before the turn at 30,000 cells, so the transient is larger than the growth.
- The window render itself builds row records for visible rows only (`⚡️sheet-index` `window`); sheet facts and row geometry are folded per page. No per-cell list found there.
- Candidates not yet excluded: the first computation of the folds, content digests and the worksheet revision (`xlsx_worksheet_address`, `geometry_key`); whatever materialises the document tree on first use (nothing per cell is in the heap dump at the load-handover growth); a `to_value` of a structure holding the pack bytes (24 B per byte on wasm32).
- Proof route: the forced-allocation stack of `207-memory-browser.sh` (xlsx-memory).

## Root of the 72 bytes per document byte (from the call graph of merged-5.wasm)

`encode_wire_serialized::<kernel::Effect>` -> `Effect::to_value` -> `<Vec<u8> as ToValue>::to_value`: an array with one 24-byte value per byte of `pack` and `spr`, then the same again when `decode_wire_effect` reads it back. Callers: `advance_typed_operation_output_inner` (load handover), `record_pending_effects`, `push_invocation_side_frames`, the relay commands.

Fix in `features-large`: the byte fields of `Effect` map through `semio_framework_value::bytes` (one octet node), law `🎠️kernel/🧪️tests/🧱️effect-octets`; `encode_wire_serialized` moves its value into the encoder. Not compiled. `ClipboardFragment.pack_bytes` is left (the shell reads it as a list). Open: `PluginExchangeOutput.effects` still encodes and decodes each effect inside one turn; carrying `Effect` there would remove the two copies.

### Withdrawn 21:06: `with = "semio_framework_value::bytes"` on the `Effect` fields

`NativeReceive` reads such a field as one base64 text only (`🌱️value/🛬️decode/🧳️owned/🌳️value`, `NativeReceiveTryMap<String> for NativeOctets`), while the native writers (`turn-result.rs` `publishEvent`, the kernel JSON twin, serde) write number arrays. The edit, its law and xlsx-memory's three files are out of `features-large` again.

Narrower form for the next pass: `serialize_with = "semio_framework_value::bytes::to_value"` (and `::optional`) on the fields, so receiving stays as it is, plus `Vec<T>::from_value` accepting `DslValue::Bytes` element by element. To check first: whether the derive wants `serialize_controlled_with` beside it. Laws to run first: the kernel `📤️return/🔤️json` tests, `turn-result.rs`, `📡️wire-effect-round-trip`.

### Narrow form in `features-large` (21:07, not compiled, review by a29f6806)

Only the guest's effect wire changes: `encode_wire_effect` writes `pack`/`spr` of `LoadDocument` and `LoadOperationDocument` as octets and `decode_wire_effect` moves them out before `FromValue`. No kernel type, derive, serde, `NativeReceive`, `Vec<T>` codec or TypeScript change. With xlsx-memory's three files. Law: `a_document_crosses_the_effect_wire_in_buffers_of_its_own_size` (`semio-plugin-reactor-turn`, `📡️wire-effect-round-trip`).

| Writer | Form of `pack`/`spr` | Reader | Reads it |
| --- | --- | --- | --- |
| guest `encode_wire_effect` | octets | `decode_wire_effect` | yes, `take_document_octets` then `FromValue` |
| `effect.to_value()` (tests, older form) | numbers | `decode_wire_effect` | yes, unchanged path |
| serde, kernel JSON writer, `turn-result.rs` | numbers, as before | `NativeReceive` | unchanged |
| guest `kernel_effect_to_wit` | WIT `list<u8>`, as before | TypeScript host | unchanged; these wire-value bytes never leave the guest |

## Whole-snapshot work in render and edit paths (21:18; from `trap-112.named` and the call graph of merged-5, not measured per path)

The source window renders on the first `surface-visible` whether or not its tab is shown (the shell asks for every window of the view state), and again after edits: a document change dirties every mounted surface (`dirty_document_surfaces`), and the shell's refresh asks for every surface again. Measured cost at 30,000 cells: the first such turn 191 ms and +80 MiB; the two following surface turns 132 and 122 ms. Scaled to 1,000 cells that is a few ms per full render, so it does not explain the ~180 ms "other" per formula entry at 1,000 cells; at 30,000 cells it would be most of it. Per-edit share still unmeasured (queued `marks` run).

| Path | When | Grows with the document |
| --- | --- | --- |
| `render_snapshot_source(_with_resources)` | every render of the source window | yes (xlsx-memory fixes) |
| `DslSnapshotDetailsProvider::source` | details window fallbacks and the provider source window | yes (told xlsx-memory) |
| `snapshot_edit_emit` (`EditRules::resolve`, `snapshot_from_edit_source`) | each edit made in the details or source window, not grid entry | yes |
| `VcsArtifactApp::read_state` (`to_json_string::<XlsxSnapshot>`) | a state read by shell or agent | yes |
| time-travel ref reads (`to_value` in a once cell) | only with time-travel bindings | yes |
| `StoreLedger::revision_value` | each edit | with the edit, not the document |
| artifact tree render | typed path reads | no whole-snapshot conversion found |
| `window_kit_snapshot_revision` | bcf, wav, html, xml editors | yes; XLSX does not call it |

Law: `🧪️tests/🔬️performance/surfaces.rs` (in `features-large`, not compiled).

## Hidden tabs are not refreshed (21:23, TypeScript, in `features-large`, script `xlsx-work/hidden-tabs.py` for `xlsx-next`)

Sender: `ShellHost/🔁️contributions-refresh` asked for every window of the mode layout, background tabs included. Now a tab behind the front tab of its stack is skipped, keeps its last content, is listed as skipped and is fetched when it comes to the front (`📋️panel-hosting/🟢️effective-mode-layout`). The window named active counts as shown (phone: one flat stack). Split and floating stacks show their front tab. Panels already behaved this way (`holdHiddenPanelsV1`, read while hidden: the tool-run panel). Agent shell ports read no window bodies (checked `🪞️agent-shell-state`, `🌉️agent-artifact-route`).

Law: `hiddenTabs` rows in `⌨️window-scope` (passes against the staged module; the other case there, a key chord row, fails in this tree and does not touch this change). No automated law covers "fetched when it comes to the front". Open: a tab shown once and then hidden stays mounted in the guest, which re-renders it after a document change; that needs a `surface-hidden` from the shell.

### `surface-hidden` for tabs sent to the back (22:16)

No new message: the shell names them in `PluginUiRefreshRequest.hidden`, sent as `surface-hidden` events, which the guest already handles; the shell keeps their last content. Script for `xlsx-next`: `xlsx-work/surface-hidden.py`. Type errors of the first check fixed by narrowing on `kind` (`uiRefreshSurfaceEvents` kinds are literals now). Suites in the stage: plugin-runtime 162, host-clock shells 7, mounted-window-fetch with window-scope 19; all pass (in a full tree with the stage copied in; the earlier chord failure was an artifact of a partial overlay). Show-after-hide in the guest is checked by reading only. The repeat type check is owed.

### Withdrawn 2026-12-24 01:05: hidden-tab work

In the merged-6 build the Source tab stayed empty when brought to the front. Cause not proven. Unverified hypothesis: `effective-mode-layout` drops the owed body before the fetch has landed, and a newer refresh supersedes that fetch. Script for other trees: `xlsx-work/withdraw-hidden.py`.

### The 69 "page turns" per entry (2026-12-24 01:07, from `marks-1000/formula-commit.json`)

69 are 69 commands, not one large one: `enter-cell`, `interactionSelect`, `ReadDocumentArchive`, 2 `ReadDocumentIdentity`, and 64 `LocalInteractionQuery` (6,684 bytes in all), which run from 446 ms to 694 ms, after the grid was painted (427 ms). The shell reads the local selection after each source change, one command per page, and a page was published after a single step of the JSON encoder. Fix in `features-large` (`🕹️interaction/📃️query`): a page is gathered until it holds 4,096 bytes (the wire already admits that), so a query is two commands. Not compiled. Still open: about four queries run per entry.

The entry's own path: `enter-cell` (58 + 45 + 10 ms turns) until 151 ms, `interactionSelect` (47 + 37 + 20 ms) until 256 ms, `grid.answer` at 354 ms, painted at 427 ms.

### Four red worksheet-lifecycle laws in `editor_laws` (02:27, `laws-s2-5.log`; by reading, not reproduced without the change)

The build holds the 4,096-byte query page. The tests send no `LocalInteractionQuery`, so no query exists while they run; the only other effect is that the stores' inline query slot is about 4 KB larger, against a 1 MiB copy grant. Failures: (a) palette under the interactive grant: command receiving stalls at `receiving:no-plan > manifest#step-slice-spent-nothing` for 256 turns, while the same commands pass without that grant; (b) navigator: `stale UI value owner`, `surface handback registry is poisoned`, `UI arena descendants remain borrowed`; (c) the turn-count law fails because its press run panics. All in command receiving and the UI arena. Not fixed, and whether they are new-base faults or were already red is not established.

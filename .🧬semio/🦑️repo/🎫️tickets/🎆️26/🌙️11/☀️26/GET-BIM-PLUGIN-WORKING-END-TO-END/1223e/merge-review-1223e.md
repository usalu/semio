# Review of the assembled tree 1223e

Tree `~/.frz/bim-1223e` on 23 December, including `inference-rehash`, `opening-first-picture` and `regions-turns`. By reading and with scripts; nothing was compiled and no Rust test was run. `N` = BIM subset in that tree, `E` = `N/✏️editor`, `I` = `N/🧬️schema/💡️inferences`, `K` = `🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference`. (P) = checked with a script or an own calculation, (R) = read.

## Verdicts

| What | Verdict |
| --- | --- |
| Assembled tree | **Yes, ready for the first compile.** No compile error found, no lost change found. |
| `inference-rehash-1223.patch` | Logic right for honest diffs. **Leave out, or take it only together with the one-line guard of M1.** |
| `opening-first-picture-1223.patch` | Compiles as far as I can read, results stay right. **M2 must be fixed before it is adopted**: it takes away the incremental step between edits. |

## Findings

### M1. Wrong result: an export between two edits can leave stale values (with the rehash patch)
`I/🕸️model-graph/📡️session/🦀️.rs` 345, `settle_rendered`.

`record()` moves `previous` ahead to the edited model at once and keeps the diff in `pending`. `settle_rendered` then runs a slice on `previous` with an **empty** diff and does not look at `pending`. The comment above it says an edit recorded since makes the revision unreadable; the code does not check that.

Case:
1. Revision A is open.
2. A storey is created (recorded, not yet rendered) and an export step runs a slice. Nodes that read a whole collection are computed with the new storey.
3. The storey is deleted. `KeyedDelta::then` cancels created and deleted, so the pending diff is empty.
4. The next run of A has an empty diff. Before the patch these nodes were hashed again and corrected. With the patch they are carried, and stay wrong until an edit touches them.

I reproduced this in a Python model of the state machine: stale nodes with the patch, none without (P). Whether the timing occurs in the app I have not seen; it needs two edits without a render between them.

Without the patch the same gap exists when the slice in step 2 finishes the run. `opening-first-picture` makes the path more frequent, because a run is now nearly always open when an export starts.

Fix: in `settle_rendered`, `if self.pending.is_some() { return Ok(false) }`, before anything else, and a test with these four steps.

### M2. Slow: after opening, every edit hashes the inputs of all checked nodes again
`I/🕸️model-graph/📡️session/🦀️.rs` 391, `step_background`, with `K/🗄️cache-and-session/🦀️.rs` `begin_update` and `finish_update`.

The background job now stops after `Demand::checks()`. Views, plans, sheets and schedules nobody shows stay open, so the run is never done.
- The first run has `touched = None`. While it is not done, `finish_update` stores `open: None` and `sound: false`. The next edit starts with `touched = None` again and can carry nothing by its diff.
- After an export has finished the run once, `touched` and `moved` grow with every edit and are never cleared.
- `begin` no longer gates an edit that touches nothing the graph reads, because that needs `open.is_none()`.

Python model, 400 rows, one row edited (P):

| Background job | Hashed per edit |
| --- | --- |
| finishes everything | 162 (most of it the real chain) |
| leaves the drawings open | 421, all demanded nodes, every time |

Values are only confirmed, not computed again, so nothing is wrong, but the cost of an edit grows with the model. The rehash patch does not help here: it saves work between slices, not between edits. `edit_cost_by_model_size` measures one demanded plan and would not show it.

Fix, one of two: let the job finish the rest as a last, lowest stage; or let the engine remember across edits which nodes an unfinished run has already looked at, and examine only what later diffs and moved parents reach. Add a law: after opening and the checks, one edit carries most nodes.

### M3. Gap: an export can be refused after the background job
Same file, 403. `rendered_revision` is set only when `open` is `None`, which no longer happens after the checks. If the job's first slice brings the session to the revision (`finish_cold` clears the field) and no window is rendered afterwards, `for_rendered_revision` refuses with "BIM inference has no completed render". Rare, since windows normally render first. Fix: set it when all stages are covered.

### M4. Minor: one kind name was not converted
`N/🚪️io/📤️export/🏗️ifc/🧷️wall-sweeps/🦀️.rs` 59 passes `"wall sweep"`; the table and the other calls use `"wall-sweep"`. The German report shows "wall sweep" instead of "Wandprofil". Fix: the hyphen. A test that every kind and code used in the exporters is in the tables would catch this.

### M5. Minor: a schedule with the id of a view
`drawn_view` solves it for sheets. Three places still compare only the id:
- `I/🖼️view-linework/🦀️.rs` 83 and 155: the scale of the schedule viewport counts as a print scale of the view.
- `I/🖼️view-linework/🔖️markers/🦀️.rs` 23: a section marker can name the sheet that only carries the list.
- `N/🧬️schema/🧬️mutations/🌊️cascade/🦀️.rs` 303: deleting the view also deletes the viewport of the schedule, and the other way round.

Ids are meant to be unique across collections, so this is an edge case. Fix: also check `table`.

### M6. A test that fails already in live, as I read it
`E/🧪️tests/🎯️refresh-scope/🦀️.rs`, `the_table_names_every_registered_command_once`: the table has 156 rows, the editor 155 commands, because `setToolOption` is listed twice. The two sorted lists differ in length. Live has 146 rows for 145 commands. Fix: remove duplicates before comparing, or merge the rows.

### M7. Live has moved on
65 files of the live BIM differ from the copy in `~/.frz/e/live` (P), among them the family window, BCF, coordination, IFC walls, gbXML tests and the editor's command table. They are not in this tree.

## 1. Compile errors at the seams
- All 326 changed Rust files, and those changed after 13:00, parse with rustfmt (P).
- Argument counts of all functions and literals of all structs, tree-wide, compared with live and with the patched state: no new mismatch (P).
- 6,698 paths of the changed files to BIM crates resolved with visibility and declared dependencies. What is left are names made by macros (P).
- `Vec<Note>`: IFC, gbXML, glTF, energy, sheets and the export command use it throughout. Texts of notes are compared nowhere (P, R).
- `Option<ViewKind>`, `PlacedViewport::table`, `StructuralFinding`, `Preview::underlay`: all uses fit (R).
- All labels used in the editor exist, none twice (P).
- Two test files of IFC are mounted by separate test targets; I read their changed lines only.

## 2. Lost changes
I made the three-way merge again from `anc`, `patched` and `live` (P):

| Group | Files |
| --- | --- |
| only changed by the patches, taken over | 533 |
| only changed in live, taken over | 94 |
| both changed, equal to the clean merge | 37 |
| both changed, differs or had a conflict | 29 |
| changed on one side or new, edited again | 19 |

I read the differences of the source files in the last two groups; every one is explained by the notes, `drawn_view`, the new crate or a test. Of the lock files, SQL and TypeScript fixtures I looked at counts only. The sealed-only parts (empty state with three starts, tool group names, workset rule) are complete.

## 3. The new crate
- `#[path]` values, `extern crate` names and the workspace entry are right; it is in the four locks that list BIM crates. Every BIM dependency is used and none is missing (P).
- `kinds` and `plan` are public modules behind `pub use nodes::*` and the re-export, so the old paths hold, with the same types on both sides.
- No `impl` for a moved type is left in `inferences`, so no orphan rule is touched (P).
- Nothing in it needs `testkit`.

## 4. Sheet with underlay and schedule
- Window, SVG and PDF use the same order. Each view is clipped to its window; schedules are drawn after all views (R).
- Picking takes schedules first, then drawings, the last drawn first.
- The layout depends on the views, the boxes of their underlays, the schedules and all viewports of the same schedule. `dirty` names underlays, viewports, views and schedules.
- The underlay scene is keyed by viewport, window, map and underlay. A changed table frame changes the layout, not the scene, which is right.

## 5. The new tests
- Both fit the types and signatures they use (R).
- The PDF and SVG test proves order, clip count and that the schedule shows no underlay. The house has no placed schedule of its own, so `viewports - 1` holds.
- The window test proves order and picking.
- Not covered: a schedule on a rotated or cropped sheet, and an underlay changed under a kept scene.

## 6. Expected values
- `diagnostics.csv` has its 14 CRLF lines and equals the patched state (P).
- sqlite: 138 tables, 4,055 rows and 258 float columns agree between fixture and tests by reading; the fixture carries the placed schedule (P, R).
- Office: 12 viewports, one of them the door list; its test allows a viewport with a table.
- Commands 155 in table and editor; `analyseModel` redraws plan and schedule. See M6.

## 7. Last fixes of the opening patch
- **Redraw and keys (S2, S3):** right. `checked()` names the plan, both keys hold a digest of ids, storeys and all points.
- **Curved walls (S4):** confirmed with an own port of the new `stretches` and my exact integration: 250 models, worst 0.00023 m³, none above 0.001 (before 0.044) (P).
- **Short slanted walls (S5):** 3,000 random footprints, worst difference 1e-16 m² (P).
- The new closures in `stretches` and `slabs` look right for borrows and copies (R).

## 8. inference-rehash
Own Python model of session, track and driver with random edits, undo, demand, short slices, changing `reuse`, deleted and recreated keys, against a full calculation (P).

- **(a) Carried over a changed input:** no, as long as an empty diff means the same input. 20,000 random runs of 40 steps and 4,000 with nodes that read whole collections: no wrong value. An empty diff over a changed input is no longer caught; see M1 for the one place in BIM.
- **(b) `since`:** right on every path. New period on any non-empty diff, kept on an empty one, `None` after a finished or gated run. `touched = None` and `reuse = false` are right: the first carries only what this period looked at, the second carries nothing.
- **(c) Counters, sweep, cache:** carried rises and confirmed falls only for continued runs. The sweep runs at the end as before, the digest is untouched.
- **(d) Compile:** both places that build `Track` and both that build `Stored` have the field. No caller outside the module names it; BIM is the only plugin that starts updates. The closure borrows other fields than `link`, which edition 2021 allows.
- **(e) The law:** proves one hash per input over all slices, and fails without the patch. It does not prove correct values when the input changes during an open run. Add a random test against a full calculation.
- It saves hashing only while a run is continued: 1.56 instead of 1.87 million hashes in the random runs.

## 9. Seams of opening-first-picture
- **(a) Checks:** `Solid`, `Region`, `Quantity`, `Totals` and `Diagnostics` are all in `Demand::checks()`, and none of them needs a plan, view, sheet or schedule. Stand-ins, missing-body findings and missing counts become complete. The job then redraws the plan; reading the key with an empty demand returns the held stand-ins.
- In a view that is not committed, the plan now asks only for what it draws, so stand-ins are missing there until the commit. I did not find a normal plan render that uses such a view.
- **(b) Schedules on sheets:** the sheet window asks for its `Sheet` node, whose ancestors include the schedules and quantities. Exports finish everything. Both are current after an edit, apart from M1 and M3.
- **(c) Meaning of `open_progress` and `checking`:** panels, status line and tests use `check_progress` and want its new meaning. Places that still take `open` as "not finished" and are now affected: `begin` (gate), `step_background` (`rendered_revision`), `settle_rendered`, `begin_update` through `sound`. These are M1 to M3.

## Not checked
Anything that needs a build; types and borrows only by reading; `regions-turns` beyond parsing; the merged schema files (GraphQL, proto, JSON schema) beyond the equality with the clean merge; TypeScript tests; how the sheet looks.

# Final check

Only what changed after the review, in `~/.frz/bim-1223e`, 23 December. By reading and with the same scripts; nothing was compiled or run.

**Verdict: yes, the tree may go to the first compile.** No new compile error and no endless loop found. M1 and M3 to M6 are solved. M2 stays open: results are right, but every edit hashes all checked nodes again.

The changed files parse; argument counts and struct literals show no new mismatch (P). The crate that mounts the instance tests has both storey mutations as dependencies.

## 1. M1 and the refused export
- `has_rendered_revision` is false while a run is open and an edit is pending. Both callers of `settle_rendered` ask it first, in the same closure. Created and deleted leaves an empty but present `pending`, so the revision stays unreadable until the next sync. Right.
- With a finished run and a pending edit the held values still belong to the old revision and are lent. Right.
- Both tests prove what they say: refused, nothing computed on the edited model, and the result equals a fresh calculation after the undo.
- **The refusal ends the operation, not the actor.** It is a value error of the work step. `🧵️retained-command/🔄️full-operation/🦀️.rs` 618 to 626 turns it into the terminal fault `interactive-job.worker-continuation` with the message, then closes the job.
- **F1, minor:** that message is English only and not helpful ("UnsupportedOwner: BIM inference has no completed render for this document revision"). IFC replaces it in some cases with a sentence about columns, which would be the wrong reason here. The refusal is now easier to meet: export, then edit before the job ends. Fix: an own fault code with EN and DE text, "The model was changed during the export. Please export again."

## 2. `claim_background` and `step_background`
No endless loop found (R). The steps I followed:
- **End of a job:** clears `background` and `unanswered`, sets `rendered_revision`. The redraw asks `answer_checks`, gets no missing work, and the poll claims nothing.
- **New window or panel afterwards:** one more job, then the same end.
- **Failed job:** `background` stays, so it is not claimed again. `findings` answers with the fault before it asks.
- **Export without a stamp (`settled` empty):** one short extra job that only settles the revision.
- **Edit between claim and job:** the old job ends, the next render claims the new revision.
- **Demanded node that does not exist:** counts as ready, so it does not keep a stage open.

**F2, minor:** a job that ends because an edit superseded it, or that the user cancels, leaves `background` at its revision. If that same revision comes back before another one was claimed, no job is due and the status line keeps saying "checking". I did not check whether an undo gives the same revision again. Fix: clear `background` when a superseded job of that revision ends.

## 3. Every render arms the poll
- One poll follows one or many renders of a turn; it is disarmed when it answers. A loop would need effects from every poll.
- `pending_effects` receives the last view of the instance, not the view of the surface that was rendered. It is the same view as before, also after a render of the status line.

| Plugin | On an extra poll |
| --- | --- |
| Flow, generation 2D and 3D | take the windows from the instance's view; return nothing or only bookkeeping without one |
| Puzzle 3D, 5D | start a run only once per request; wake a run that is still live |
| FEM 2D, 3D, Draw | act on their own pending requests, which are taken once |
| BIM | `claim_background` and `claim_decode`, see 2 |

- Generation 2D and Puzzle wake a live run on every poll. If its progress redraws the status line, it is woken more often than before. That ends with the run; I would watch it once in the browser.
- The new test reads the source text. It proves the line and the order of the calls, not the behaviour.

## 4. M4 to M6
- `Viewport::draws` is used for print scales (drawing and dependency) and for markers. The cascade decides by `table` whether `view` names a view or a schedule. Right.
- The kind is now `wall-sweep`.
- The refresh test removes duplicates before comparing and has a fitting name.

## 5. regions-turns: tests to look at first
I found **no test that compares an exact number of retirement turns**; what I found are upper bounds, and those stay valid with fewer turns. So I do not expect new numbers. These tests go through the changed release of `NumericIndex` and are the first to look at if something fails:
- `neutral_numeric_original_cursor_matches_independent_json_map_and_physical_receipts` (numeric scratch, work)
- `numeric_scratch_retained_pages_match_shared_admission_and_close_contract` (own close path, probably unaffected)
- `retained_physical_numeric_scratch_matches_reference_and_allocator`, `retained_physical_boolean_and_trace_children_obey_allocator_grants`, `retained_physical_curved_boolean_children_obey_allocator_grants` (pixels)
- `boolean_retirement_hands_off_owned_sources_and_drains_private_arrangements`, `neutral_boolean_job_keeps_one_original_stock_through_real_geometry_and_fault_custody` (2D booleans)
- `path_boolean_retirement_composes_child_owners_and_keeps_completed_output` (paths)
- `trace_retirement_transfers_masks_and_drains_every_actual_phase_under_exact_grants` (trace)
- `trace_compaction_and_retirement_resume_after_source_abandonment` (tool run)

They check grants and released bytes per step. A release in one piece asks for larger grants, which is where they could fail. I did not read the tests of the layout and raster plugins that use the index.

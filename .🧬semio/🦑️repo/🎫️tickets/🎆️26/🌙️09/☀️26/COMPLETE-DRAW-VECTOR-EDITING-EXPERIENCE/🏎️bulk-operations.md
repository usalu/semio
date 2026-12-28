# Why Ungroup (and duplicate, delete, patch) grows with the square of the drawing

Measured 26 December on the load bench (`🧪️load-bench`, `OPS=<n> STEPS=…`), second build's component, one process, an imported SVG group of n rectangles.

| n | Ungroup, cap off / cap 1M (s) | fuel | copied | released |
|---|---|---|---|---|
| 150 | 1.7 / 2.4 | 1.7 M | 84 MB | 170 MB |
| 300 | 5.5 / 6.7 | 4.9 M | 290 MB | 640 MB |
| 500 | 14.0 / 15.7 | 12.4 M | 750 MB | 1.7 GB |
| 1000 | 55.7 / 54.2 | 47 M | 2.9 GB | 6.9 GB |

At 150 shapes: duplicate all 2.0 s (103 MB copied), patch a field of all 2.4 s (146 MB), delete selection 1.9 s (109 MB), undo of the delete 0.8 s (6 MB). The host's loan cap adds at most about 20 % in the middle sizes and nothing at 1000. `commit-hold` is in the shell funnel, which the bench bypasses: not measured.

## Cause
- Ungroup plans one `ReorderLayer` per child (plus a transform and a visibility mutation when they differ) and one `DeleteLayer` (`✏️editor/🎮️commands/🎛️edit-selection/🧩️ungroup/🦀️.rs`): about n mutations for n children.
- Every mutation is applied to a whole document: `DrawingDiff::apply` clones the snapshot and then the layer list again (`🧬️schema/🔺️diff/🩹️apply-delta/🦀️.rs`, `apply` and `apply_layers_delta`), and the planner applies each one to its own working copy (same file as above, `append`).
- Copied bytes per mutation grow with n (0.56, 0.97, 1.5, 2.9 MB at 150 to 1000): the total grows with n². Same shape for the other bulk commands.
- Not looked at separately: outline and scene rebuild. The component is stripped, so `--cpu-prof` has no function names.
- Earlier reading of the same code: `🏔️large-drawings.md`, "Document copies" (1 + 3 per planned mutation).

## Cure, not an edit list: it is not local
1. **One mutation per bulk edit (the cure).** A mutation per bulk command (ungroup, delete, duplicate, patch of many) whose diff is one `DrawingLayersDelta`, which apply already supports: one publication, no working copy in the planner. Expected to grow about linearly (inferred, not measured). Cost: a new mutation kind each (schema and its mirrors, codec, inverse, history label, laws), draw plugin only, needs a component build.
2. **Smaller first step, constant factor only.** Apply in place (steps 1 and 2 of the plan in `🏔️large-drawings.md`): about a third of the copies, still n².
3. **Later.** Shared layer rows (step 4 there, `🧩️prepared-copies`) make each copy cheap and help every edit.

For the third build: 1 for ungroup and delete first; 2 only if 1 does not fit. Nothing for the preview.

## Comparison of A and B (a9ff, 26 December, 20:55; by reading)

**Where the copies are made**, per operation of one edit: the planner applies each to its working copy and publication applies it again; each apply clones the snapshot and then its layer list (`apply-delta/🦀️.rs`, `apply`, `apply_layers_delta`; `apply_diff_cold` clones the base first). Three copies per published operation (`🏔️large-drawings.md`, "Copy count").

| | A: one working copy per edit | B: one operation per action |
|---|---|---|
| State | **written**: `🧩️prepared-copies/apply.py`, then `apply-one-copy.py`; both `check` clean on the live tree at 20:54; never compiled | `apply-list-operations.py` (1,873 lines, 8 new leaves) is written against the tree after phase B and shared rows; does not apply today |
| Local? | **no**: draw's apply (in place, atomic, journal) and framework store (folds; publication and paged preparation take over the staged copy) | draw only, but schema, mirrors, codec, inverse, history words, laws per leaf |
| Files | about 11 (6 + 5) | several times that |
| Format | unchanged | new mutation kinds, appended: old files stay readable; an older page refuses a file that uses them |
| Undo, merge, history | same operations; the risk is atomicity (a refused edit must leave the document as it was: 33-row refusal law) and the ownership change in publication | new inverses; a list leaf conflicts as one unit; history shows one line per action |
| Gives | copies linear; lookups stay quadratic but cheap at 1,000 | also ends "1,000 history steps for one action" and the operation-count matter |

**Recommendation: A for the third build**, `apply.py` first and `apply-one-copy.py` second, each removable; drop A if it needs more than two compile rounds. **B can come later without breaking files**: it only adds kinds. (My earlier "decide before the first release" was about counting history per action instead of per operation, not about new mutation kinds.) With `apply.py` alone publication still copies once per operation, so the growth stays quadratic there.

**Laws:** `bulk-copy-law` (list; planner path, 100, 300, 1,000 operations, red today). **Missing:** the same count for publication, and the batch refusal law of the publication change; both need the store harness. **Expected gain: inferred, not measured.**

## The refused-batch law (a9ff, 26 December; written, not compiled)

**Is A built as "throw the working copy away, replace the original at the end"?** For the edit as a whole, yes: the items of a batch write into the staged post, which only this edit holds; the live document and history are replaced once, at publication; a refusal or a cancel retires the staged post with the preparation. Inside one operation, no: draw's `apply` writes in place and takes its writes back through a journal (no copy per operation, that is where the speed comes from). `refusals.rs` of the diff (33 rows, a document compared before and after) is the law of that journal. Nothing needed rebuilding.

**Laws (list `bulk-refusal-law`; one more file written directly):**
- `a_refused_edit_of_many_layers_changes_nothing` (draw app, publication included, holds before and after A): refused at first/middle/last layer of 1, 2, 100, 1,000 (`toPath` meeting a text); refused by the layer cap for 1, 2, 100, 1,000 copies; after each: snapshot (the layer tree is drawn from it; the panel itself is not rendered), pack and spr equal byte for byte, and the next edit works.
- `a_refusal_or_a_cancel_at_any_place_leaves_everything_as_before_and_the_next_edit_works` (store, demo mutations, in `🧩️one-copy/🦀️.rs`, mounted by `apply-one-copy.py`): 1, 2, 100, 1,000; refused at first/middle/last; cancelled in the middle; no history room; document, generation, revision, history, holders, stored bytes and what left the store unchanged; next edit works. Cancel and history room are proven here only, not with draw's mutations.
- `the_bytes_of_publishing_a_bulk_edit_grow_linearly` (draw app; 100, 300, 1,000 layers hidden in one edit; per operation at 1,000 at most twice that at 100). Expected red without A.

The list also raises the close bound of the test double (4,096 → 1,048,576 steps) and switches `history-limit` on for the sync test crate.

**Rule:** at most two compile rounds, otherwise A (and these two lists' red law) stays out of the third cut.

### Writing in place is declared, not assumed (a9ff, 26 December)

`ColdMutationDiff::REFUSAL_LEAVES_UNCHANGED`, default `false`. Only a declaring artifact is written in place: the replay fold over an `Arc` (`apply.py`) and the taking over of the staged post (`apply-one-copy.py`). Every other artifact goes the old way, onto a copy. Declared by draw's `DrawingDiff` (proof: the 33 rows of the diff's `refusals` law) and by the store's `DemoDiff` fixture. Law: `an_artifact_without_the_declaration_still_gets_the_copy` (`🧩️one-copy/🦀️.rs`).

Unchanged by A and not covered by the declaration: `ColdReplayProjection` already folds in place for every artifact today (`fold_operation_into`).

**Modes of `apply.py`:** `apply-draw` = draw's apply and planner only, no framework file (the fallback for the third cut if the store part costs more than two compile rounds; then `apply-one-copy.py` is not run). `apply` = that plus the declaration and the replay. `check` writes nothing.

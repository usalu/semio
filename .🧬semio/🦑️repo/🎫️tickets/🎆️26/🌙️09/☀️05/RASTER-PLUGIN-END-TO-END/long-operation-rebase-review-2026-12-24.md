# Review of `long-operation-rebase.patch` (raster-content, 2026-12-24)

**Verdict: in with changes** (1 and 2 before landing; 3 and 4 small, same round). By reading `/private/tmp/l2`; nothing compiled or run.
Reviewed file: sha256 `2d32d133…` (13:56), **not** the `c607d89a…` named in the request.

Paths: `U` = `…/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs`, `R` = raster `…/✏️editor/🎞️reserved-import`.

## Rebasable
Only `importPngFile`, which is two operations: an image import and a raster JSON document import (`R/📂️file/🦀️.rs` `step_json`). Adding a pixel layer is right to rebase; the JSON import is not.

## Must change
1. **The document image budget can be exceeded.** `admit_new_image(input.snapshot, …)` (`R/📂️file/🦀️.rs` `step`) judges the snapshot captured at admission, and nothing judges again after the rebase. Two imports of 3000² (48,000,000 stored bytes each) both pass against the empty document and both publish: 96,000,000 against a budget of 62,914,560, above the 80 MiB archive limit, so by the constant's purpose the document can no longer be saved. Same with a collaborator's image arriving meanwhile. `📏️image-storage::admit_mutations(live snapshot, mutations, locale)` exists: run it where `U` adopts the live revision and refuse with `raster.image.too-large`. The patch's two-import law uses 96² and 32² and cannot see this.
2. **JSON import must stay strict.** `raster_document_append_mutations` (`🚪️io/🏭️format-bridges/🧩️append/🦀️.rs`) builds its rows against the captured document: ids are `claim`ed against its ids (two imports of the same file, or a remote one, claim the same ids: `create-layer` answers `mutation.duplicate-id`, fatal), `change-canvas` and `change-guides` carry `expected` values, and "current is empty, take the canvas" is decided before another edit added a layer.

## Should change
3. **The photo does not land on top.** `CreateLayer.index` is the captured `layers.len()`; `create-layer/🔺️diff` clamps with `min`, so a layer added during the import ends up **above** the photo. The law `an_edit_during_an_import_keeps_the_photo_on_top_of_it` only counts layers. Send an index that always means "end" (`usize::MAX` is clamped) and assert the order.
4. **Cancel authority after the adoption.** The patch overwrites `mounted.operation.generation` and `base_revision`. `dispatch_operation_cancellation` (`🧵️command-routes/…/🚦️actions/🦀️.rs`) refuses a cancel whose generation differs, so a client holding the admitted generation gets "operation cancellation authority does not match" while the publication runs, and the cancellation lease keeps the old key (`ToolCancellationLease::rebind_keyed` exists and has no caller). Either keep the operation's identity and move only `artifact_generation`/`canonical_revision` in the freshness check, or rebind the lease and accept the admitted generation.

## The five questions
- **Publish onto a document whose assumption no longer holds?** Layer deleted or group moved: no dependence for the image path (top level, fresh random ids). Canvas resized: the image path reads no canvas; the JSON path does (2). Budget: yes (1). Document replaced: the two `reset_with_root_commit` paths pin the mounted operations; an operation not yet mounted is refused by the frontier check at mount. Closed: unchanged. Permission withdrawn: publication checks no role, before or after the patch (viewer is refused at dispatch only); a hub refusal was not traced. Time-travel preview: not checked.
- **Undo order, second client?** The publication builds its edit on the live head, so one undo removes the import, after whatever was done meanwhile; a remote edit moves the same revision. An undo made during the import loses its redo when the import commits (acceptable, worth knowing).
- **Memory released exactly once?** The patch adds no owned value and leaves cancel, close and trap paths as they are; the rebase writes plain fields after `reject_cancelled_publication`. While a transaction is open the decoded result stays held, and the stall streak is reset, so a transaction that never closes holds it until cancel.
- **Starvation by strokes?** Not while a stroke is merely open (it waits, and adopts afterwards). But once `pending_artifact_publication` is set, `rebasable` is false, and the publication cursor rotates among mounted operations, so a stroke can commit during the batch: `U` then ends the import as stale (also `admit_apply_batch_for_purpose` requires the exact frontier). For 12 MP colour counts about 400 turns, so someone who keeps painting loses the import almost surely. Colour's note names this as stage 2; it is still better than today. Cheapest remedy to consider: hold other **local** document publications while a rebasable batch is in flight; remote edits need the give-back-and-readmit of stage 2.

## Against colour's note
Agrees on the publication window and child groups. Differs: "insertion place" (3), and budget, JSON import and cancel generation are not mentioned.

## Second look: sha256 `4dcfa6fe…` with `image-limits-on-l2-2026-12-24.patch`
**Verdict: in.** By reading; nothing compiled or run.

- The two patches share only `🎞️reserved-import/📂️file/🦀️.rs`; both apply to copies of l2 in either order without rejects.
- Budget: `admit_rebased_publication` → `image_storage::admit_mutations(live snapshot)` → `admit_exchange`, so the rebased check uses the new 73,400,320 total and 66,977,792 per edit, the same rule as the reducer's. It re-runs if the document moves again before admission; once a batch is pending a move still ends it as stale, so two admitted imports cannot both publish.
- JSON import: its rows use `current.layers.len() + offset`, never `u32::MAX`, or change canvas/guides, so it stays strict.
- Order: the image import appends at `u32::MAX`, clamped to the end. There is no anchor by layer id in this patch.
- Cancel: `operation.generation` is no longer overwritten; only the artifact frontier moves, so the admitted generation stays valid. There is one generation, not two.

Not blocking:
1. The hook accepts an emission of assets only (a JSON document with images and no layers), whose claimed ids can collide. Also require a `CreateLayer`.
2. No law for the budget refusal or the strict JSON case; a unit law on the hook alone would be cheap.
3. `mounted-tests-split-on-l2.patch` rewrites `mounted/🧪️.rs` from a fixed list and would drop the new `🔁️import-rebase` include: regenerate or add it if the split is applied on top.

## Third look: sha256 `bd8a4cc4…` (anchor placement)
**Verdict: in.** By reading; no rejects on l2; not compiled. The mark is resolved at the admission site against the same frontier the admission requires, and put back when admission is not funded. A normal import now also lands above the active layer. Not blocking: `place_publication` should require the `\u{1f}` in `parent_id` before treating it as a mark; the two-3000² law counts layers only, so a stale end would also satisfy it (assert `raster.image.too-large`).

## Difference `4dcfa6fe…` → `bd8a4cc4…` (now `long-operation-rebase-with-anchor.patch`)
**Verdict: not in.** This replaces the "in" of the third look, which missed the two points below. By reading.

1. **Locked group.** `placement::resolve` (`🎞️reserved-import/📂️file`, mod `placement`) returns the anchor's parent without looking at locks. With the active layer inside a locked group, the photo becomes a child of that group and inherits the lock (`🌳️layer-tree-helpers::layer_protection`): a locked group changes, and the person cannot move or delete what they just imported.
2. **Clipping stacks.** It returns `anchor position + 1`, and `rows()` carries no `clipping`. A layer above the anchor with `clipping` set (clipped to the anchor or its base) then clips to the photo, which is unclipped: the look of the existing layers changes. It should skip the following siblings that clip.

Append-at-the-end (`4dcfa6fe…`) has neither problem. Resolution by id is otherwise right: anchor deleted (top of its group), moved to another group (followed), group deleted (very top).

Laws: the fixture has no locked or clipped case; `a_deleted_anchor_puts_the_photo_on_top` leaves the photo as the only layer, so it proves arrival, not position; the cancel-while-publishing law breaks as soon as the stage reads `Publishing`, which may be before the adoption it names; the two-3000² law counts layers only.

## Follow-up `9d1b1b73…` on top of `4dcfa6fe…`
**In.** By reading; applies to l2n. Requires a `CreateLayer`; adds the JSON-stays-strict law and the two-3000² law (which counts layers only, so it would also pass on a stale end; colour notes it may exceed the fixture copy stock).

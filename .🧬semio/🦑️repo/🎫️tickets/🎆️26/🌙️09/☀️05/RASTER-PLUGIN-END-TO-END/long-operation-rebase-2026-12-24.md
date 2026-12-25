# A long operation must survive other edits (raster-colour, 2026-12-24)

Patch `long-operation-rebase.patch`, against l2 (with the worker turn budget). Not applied, not compiled.

## What the patch does
- Contract: `ToolFreshnessPolicy::RebaseBeforeExposure`, declared with `.rebasable()` (`🎯️action-bus`). Only `importPngFile` declares it.
- A rebasable operation whose document moved **before its publication began** adopts the live revision and publishes its prepared result on top. Nothing is recomputed, so this costs nothing and needs no attempt limit.
- While a tool transaction is open it waits instead of being refused.
- Same write path as before: the same mutations, admitted by the same store call; one import is one undo step, after whatever was done meanwhile. A collaborator's edit moves the same revision and takes the same path.
- After the document itself is replaced, pending operations are made strict again, so nothing lands in another document.
- A closed instance cancels its operations as before.

## After content's review (`long-operation-rebase-review-2026-12-24.md`)
- Rebasing is now opt-in twice: the contract (`.rebasable()`) and the app's `admit_rebased_publication`, asked with the live snapshot. Raster answers `true` only for its own appends (asset rows and a top-level `CreateLayer` at the end index), so the raster JSON import stays strict.
- The same hook runs the image byte budget against the live document and refuses with `raster.image.too-large`.
- The photo import appends at the end (`u32::MAX`), so it lands on top; the law asserts it.
- The operation keeps its admitted generation and base revision; only the artifact frontier moves, so a cancel with the admitted generation still matches.
- No law covers the budget refusal or the strict JSON import.
- Not taken: holding other local publications while the batch runs. A held stroke would be stale once the import commits, so it only moves the loss.

## Files
- **Version 2** (assembled in `l2n`, checked): `4dcfa6fe…` plus `long-operation-rebase-followup.patch` (`9d1b1b73…`). The photo appends at the top. Unchanged from here on.
- **l3:** `l3-long-operation-rebase.patch`, one patch against l3 (dry-run clean, not compiled, not reviewed): rebase, placement above the layer active at the start, the hook and laws.
  - Locked: never inside a locked group; the photo goes directly above the outermost locked ancestor.
  - Clipping: above the whole clipping stack of that place.
  - l3 differences: no byte-budget re-check (l3's tiled images hold no inline bytes, so the two-3000² law is dropped); the laws live in the documents test crate and answer blob writes; layered (PSD) and JSON imports stay strict.
- `l3-origin-anchor-on-l2.patch`, `l3-origin-after-review-on-l2.patch`: the l2-based drafts it was ported from; not to be applied.

## Correction: local ordinary commands wait for the import
The rebase matters for undo/redo and collaborators only. A local stroke or layer command queues behind the import. `long-operation-rebase-queued-laws.patch` (on `l2n`, `8284ddca…`) rewrites the version 2 laws that assumed otherwise: add, stroke, cancel and strict JSON would have failed. `l3-long-operation-rebase-queued-laws.patch` does the same on l3 and restores the two-imports and collaborator laws, which my port to l3 had dropped by mistake.

## What it does NOT do (stage 2)
- A change **while the publication is running** (~18 turns at 1000², ~400 for 12 MP) still ends the import as stale. It needs the admitted publication to give its mutations back, then admit again (bounded attempts, then a message in en/de, the decoded image kept for "try again"). I did not read the store's abort path far enough to write it.
- "Try again" with a kept image: not designed beyond the line above.
- Composed child publications (`🪆️child-group`) keep the strict check.
- No TypeScript twin changed: the freshness policy exists only in Rust, I found no schema for it.

## Strict operations today
All of them lose their work the same way (the same whole-document check): apply filter, gradient, fill region, fill selection, magic erase, transform image, merge down, flatten, select pixels, mask from selection, paint and retouch stroke, export (reads only). Paste only adds layers and could declare `.rebasable()` after its parent handling is checked.

For the rest, "the whole document is unchanged" is stricter than needed. Enough would be a declared read set, compared at publication: layer id, pixel content hash, mask hash and the properties the result depends on (for merge and flatten also order, visibility, opacity, blend, transform). Design only.

## Laws in the patch (`🔁️import-rebase`)
Another layer, a brush stroke, an undo and a cancel while an import prepares; two imports at once; a second client's edit folded in while the first imports. None has been run. The deleted-parent case has no law: an import has no parent group.

The old undo-law patches (they asserted that the import is discarded) are removed; l3 still carries that law and it must go when this patch lands there.

## Performance goal for l3 (tiles)
Commit of a stroke: turns proportional to the area painted, not to the layer (today about 250 turns at 4000² whatever the brush).

# FEM 3D misc rows (fresh wasm, live runs misc3d/1 to 3)

All four rows were rerun live against the 02:41 wasm (`🗑️generated/misc3d/{1,2,3}`, probe `matrix-v3/misc3d-probe.mjs`). All four are harness defects or wedge symptoms; no TS or Rust product change was needed, so no product law is added.

## 3d.del.inspection-loadCase: READY (harness fixed)
- Cause: the harness expected a removal for 3D, but load case `dead` is referenced by combination `uls`, so the product refuses correctly with the typed notice `fem3d.remove-selection.load-case-referenced` (EN+DE exist, with a Rust law in `remove-selection/tests/unit` that already covers it). Entities 47 -> 47 is the correct result. The delete was not lost.
- Fix: `matrix-v3/checks-core.mjs` REFUSAL now expects the "still used by the combinations" notice for 3D too (it was 2D only).
- Live: PASS, notice "Nothing was removed: the load case 'dead' is still used by the combinations uls. Remove or change those first.", entities 47 -> 47, fatal=0.

## 3d.res.error-caption: READY (harness fixed; one wasm probe line still counted as fatal)
- The "210000000000" readback is correct: the refusal (`patchMaterial refused: dispatch-failed`, patch `fem3d.patch.material-value`) keeps the old value. The row already treated this as `refusedKept=true`.
- Real failure: the restore step. `selectRow` cannot reselect the already selected steel row, because the tree row text starts with the name "Steel S235" and the selection id is "steel", so the "selection changed" wait never fired and `valid edit` was false. A valid edit to 200e9 works (probe p2: 210e9 -> 200e9 in 3.5 s).
- Fix: `editField` takes `stay` (skip reselect); the row restores the original 210e9 (it previously "restored" to 200e9, a different value) and prints the restore result.
- Live (misc3d/3): refusedKept=true, solved again "Case: dead", valid edit true, re-solved. The only remaining failure is `fatal=1` from the console line `[PROBE-BT] unsupported backtrace`: it matches the harness `/Unsupported/i` fatal pattern. The string is not in the working tree sources, so it comes from a diagnostic build of the wasm, and the line appears on valid edits too. It disappears with the probe-free wasm. The same wasm logs `[PROBE-DENY] RetainedCloneGrant` errors (depth demand 4 vs grant 1), which belong to the wedge owners.

## 3d.util.option-scale-axes: READY (only fails behind the wedge)
- Live in isolation, three times (misc3d/1, 2-sweep, 3): PASS, imageRestored=true. The earlier failure (p00) logged `interaction selection lost reason=store-readback-lost` right before, i.e. the gumball was drawn for a degraded selection after prior rows: wedge family, owned by others. No harness or product defect found. If it recurs in the full sweep, it belongs to the wedge.

## 3d.clip.copy-paste: READY (only fails behind the wedge)
- Live in isolation: PASS (paste effect after 2.5 s). The earlier failure logged `clipboard.copy.empty-selection` and `clipboard.paste.empty` (typed refusals, correct for an empty selection) after `selection lost reason=store-readback-lost`: `selectRow` had not actually selected the element, so copy copied nothing. This is the "3d.edit.* not selectable" wedge (selection lost after prior edits), not a clipboard defect.

## Changed files
- `matrix-v3/checks-core.mjs` (3D load case refusal expectation)
- `matrix-v3/lib.mjs` (`editField` option `stay`)
- `matrix-v3/checks-results.mjs` (error-caption restore to original value, no reselect, prints restore result)
- `matrix-v3/misc3d-probe.mjs` (new probe)

READY (TS live)

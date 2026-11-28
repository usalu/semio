FINAL (2026-11-28 19:40: cured, sleeping-person peak RSS 6.5 -> 5.0 GB and live heap flat across poses; model-catalog green for 12 human assets (14 tests), model-exports 18/18, model-digests 43/43)

# 🫗️ Closing Report, Lane MC-LEAK

Paths: `R` = `/Users/ueli/Documents/semio`, `S` = `R/🎓️teaching/🏛️architecture/🧍️staffage`. Every run went through `repo capacity run` (two requests at most); the output of the runs is deleted with `🗑️generated`, the scripts stay in this folder.

## 1. Verdict on the incident

The coordinator's correction holds: it is one heavy asset, not accumulation across assets. The eight earlier assets are flat (footprint after each asset 219 to 496 MB, `catalog-memory.ts`, before the fix). `sleeping-person` alone (11.7 MB document, 587 bones, a 2.3 MB clip `turn-over`, three poses, two clips, a thermal emitter) reached 7.4 to 8.2 GB footprint and 6.5 GB RSS in one process, 8238 MB in the vitest worker.

## 2. What held the memory (measured, in order of size)

| # | Holder | Measured | Cure |
| --- | --- | --- | --- |
| 1 | `TRACKS` of `💨️transport` kept the latest **six** transport tracks per asset (every state and thermal field of the history of a pose or clip, about 400 MB each for this rig); the live heap grew 467, 849, 1261, 1730 MB over the three poses and the first clip, then plateaued at 1.7 GB (`per-file.log`) | footprint 4 to 6.8 GB between files | keep **one** track (`tracks.size >= 1`); heap stays at 485 MB and falls to 39 MB between files, footprint 600 MB, RSS peak 3.1 GB (`per-file2.log`) |
| 2 | `instantsOf` kept the structural result of **every frame** of a clip (4.5 MB per frame, 241 frames, `instant-parts.ts`) for all 12 scales and modes, although a fragment reads it once | `modelOfAsset` of `turn-over`: live heap 1.26 GB, RSS 3772 MB, footprint 2.9 GB | `analytic.structure` is a getter that solves where it is read and keeps nothing: live heap 185 MB, RSS 1129 MB, footprint 0.12 GB (`fbx-turn.log` vs `fbx-turn3.log`); the model is the same, the structure of a frame is solved once per structure scale instead of once |
| 3 | The volume model evaluated every instant eagerly (`evaluate`: front and plan projections and kinematics nobody reads) | removed with `evaluateDrawing`, whose lazy members give the same values on a read | |
| 4 | `featureEdges` keyed a string per vertex and an object with two arrays of normals per edge | transient of several GB for 400 000 triangles | vertices welded by a sort over quantized positions (`Int32Array`), edges by a numeric key and flat arrays; the first two normals are kept; the output is identical (feature-edges tests against `three`'s `EdgesGeometry`, model-digests) |

Not the cause: the volume memo, GLB or FBX buffers, three's `FBXLoader`, the assimp heap, glTF-Transform documents, the catalog loader and vitest closures (the heap of the eight assets is flat; `sleeping-person` alone is what the guard could not carry). A GLB of one pose of `sleeping-person` is small (397 116 triangles, peak RSS 1.6 GB, `pose-glb.log`).

## 3. Before and after, footprint in MB after each asset (one process, `📏️catalog-memory.ts`, forced collection)

| Asset | Before | After |
| --- | --- | --- |
| presenter-at-flipchart | 219 | 148 |
| runner-with-blade-prosthesis | 434 | 123 |
| running-child | 377 | 241 |
| schoolchild-with-backpack | 482 | 192 |
| seated-guitarist | 385 | 292 |
| seated-office-worker | 496 | 198 |
| seated-reader | 415 | 279 |
| skateboarder | 483 | 214 |
| sleeping-person | peak 7406 to 8229 (trace), 3008 after the export | 1692 after the asset; peak RSS 5005 (before 6458 to 6686) |
| standing-adult | not measured before | 817 |
| standing-desk-worker | not measured before | 651 |
| standing-phone-user | not measured before | 523 |

Flat over the 12 assets: after `sleeping-person` the footprint falls again (1692, 817, 651, 523). The peak is the largest single asset. Per file of `sleeping-person` (`per-file2.log`): live heap 485 MB flat over 36 files, 39 MB between the turn-over files.

Peak RSS of the process of `sleeping-person` is still 5.0 GB (zip and audit read the files of the asset, 141 MB array buffers and 541 MB external at the end). It is below the 8192 MB cap and the guard did not cancel; a streaming zip and audit would lower it further and is the next step if a heavier asset is authored.

## 4. Proof

- `🧊️model-catalog`, the 12 assets (8 passed before, `sleeping-person`, `standing-adult`, `standing-desk-worker`, `standing-phone-user`): 14 of 14 tests green, 1614 s (`sleeping-person` 392 s), vitest worker not cancelled.
- `🧊️model-exports`: 18 of 18. `🧊️model-digests`: 43 of 43 (digests unchanged: the cures do not change a byte of output).
- New `🫗️bounded-model-export` (feature and test): the heap after a forced collection does not grow by more than 16 MB from the second to the last of seven poses of `used-crt-television` and of five assets. Red with six tracks (24.7 MB, first version 87 MB without a reliable collection), green with one. It forces the collection with `Bun.gc` or `--expose-gc` under node.
- `repo typecheck` of the four touched files: passed. `📏️feature-edges` (three's `EdgesGeometry` as reference): 9 of 9.
- `🧊️model-scales` and `🧊️model-glyph-size` exceed the 15 s budget of `repo test-file` on the loaded fleet; they did so identically with my edits taken out one by one (volume and edges restored to HEAD), so the cause is the budget under load, not this lane. They were not run under vitest here.

## 5. Changed files

- `R/🧰️framework/🔨️modules/🧊️3d/🗿️model/📏️edges/🟦️.ts` (`weldGroups`, flat edge tables)
- `S/🔨️modules/🧊️volume/🟦️.ts` (`evaluateDrawing`, lazy structure)
- `S/🔨️modules/💨️transport/🟦️.ts` (one track per asset)
- `S/🧪️tests/🫗️bounded-model-export/🟦️.ts` and `🥒️.feature` (new)
- in this ticket: `📏️catalog-memory.ts` (`--gc-progress`, `--snapshot`), `📏️fbx-phases.ts`, `📏️instant-parts.ts`, `📏️pose-model.ts`, `📏️pose-glb.ts`, `📏️per-file.ts`, `🧰️run-vitest.sh`

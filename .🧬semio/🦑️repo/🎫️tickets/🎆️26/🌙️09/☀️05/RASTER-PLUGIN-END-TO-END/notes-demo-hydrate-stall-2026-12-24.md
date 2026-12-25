# ⏳️ Demo load stalls at 222 of 223 in HydrateParent: read on l1 (2026-12-24)

No cause is established. The message colour recorded is truncated; its hydration part names the exact inner phase and wait and has been asked for.

## What the reading gives
- `op=35` is the archive load's operation id (`archive op={operation}` in `document_load_diagnostic`), not the 35th edit.
- `222 of 223` is a unit count, not an edit number. The status adds the hydration's own `completed` and `total` to the load's, and the hydration's total is history records plus one. One unit missing therefore most likely means: all 222 records are done and the final part of the hydration (fold handoff, replay, retirement, close or finish) is not. So no edit of the Demo is singled out, and a parent later in the archive is not involved.
- "guest-internal stall" without a starved axis means the ladder found the archive unit funded, ran it, and it returned no progress and no spend.
- Where the hydration can do that forever: a fold quote answers `Wait` when the need exceeds what is left at that moment but not the turn's ceiling (`fold_quote_verdict`). The archive unit does not get a turn of its own, so what is left can be less than the ceiling on every visit. The same holds for a retirement step the remaining grant cannot fund. Both are possible; neither is shown.
- The ladder's quote for `HydrateParent` (`document_archive_load_demands`) names the envelope birth only, not the demand of the retirement in flight. It does not explain a stall by itself: the unit already gets the whole loan.

## The four corrected places
They are not in p6, where the stall was seen, so they did not cause it; none of them is on the hydration path. Each waits only while the current turn has no item left (the context admission also while the turn cannot fund its own demand), and every host turn renews that. One risk remains in the context admission: a demand above any turn's ceiling used to fail with a refusal and now waits. It is not reached by a document load.

## `demo-hydrate-stall.patch` (on l1, which already has the sweep; not compiled, not run)
The sweep already reaches `HydrateParent` (every load passes it) and ends on the guest's own stall fault, but its native grants are far above a browser's. The patch adds the Demo load under Raster's own host grants (`raster_mounted_owner_policy`, maintenance and preparation), a limit of 256 turns without movement, and the full fault text and load diagnostic in the failure. If the stall is a budget matter it shows natively with the inner phase and `last_wait`; if it passes, the cause depends on something the native run does not have (the browser's clock, or its order of polls and cleanup).

No code outside the test is changed: a correction without the inner phase would be a guess.

## Update: colour's two full faults

Read from them:
- `demand = copy 0, capacity 0, release 0, depth 1` is the quote for `HydrateParent` **while no hydration exists yet**, and nothing follows `history[absent]`: hydration never started. The candidates above (fold quote, retirement) are therefore wrong.
- So the load stands in the paged-parent branch: either `PagedArchiveParent::advance` returns nothing (Raster's own `RasterPagedSnapshotReceiver`), or it says ready and `take_initial` hands over nothing.
- `advance` refuses a silent receiver after 64 idle turns, but a turn that spends fuel, or a ready receiver, resets or bypasses that count. Either way it can stand silently, as seen.
- My sweep and `demo-hydrate-stall.patch` never enter this branch: they admit the archive whole. That is why they cannot reproduce it.

`demo-paged-load-law.patch` (on l1 with the sweep; not compiled): loads the Demo through `load_paged_document`, under the fixture's grants and Raster's host grants, and adds `parent[command, hashed, receiver, ready, idle, pending]` to the load diagnostic where there is no hydration yet. A failure then says which of the two it is. No behaviour is changed.

## The paged receiver, read on l1 (2026-12-24)

- **Who has one:** Raster (`RasterPagedSnapshotReceiver`) and CAD declare their own; every other owner gets the framework's `WholePackReceiver`, which decodes the whole Pack in one step.
- **Order:** `ValidatedSnapshotRecordReceiving` receives the native record → after its checkpoint it is ready → the Raster receiver takes the record → `RasterPagedSnapshotTransform` runs (structure, layers, assets).
- **Ready:** the transform is in its asset phase, the asset cursor is at `Ready` and the snapshot is there.
- **Who collects:** the archive ladder in `HydrateParent`, through `PagedArchiveParent::take_initial`, with the maintenance loan.
- **Silent holes:** `advance` counts a turn as idle only when nothing was posted **and no fuel was spent**; a ready receiver whose `take_into` hands nothing over is never counted at all.
- **Cause:** not found by reading. The record handoff, the transform's quotes against the grants the parent issues, and the asset cursor's work claims agree with each other wherever I followed them. No `raster-paged-receiver.patch`: it would be a guess. The paged laws name the receiver state when they fail.

## `demo-paged-load-sweep.patch` (on l1, which has the first paged law; not compiled, not run)
The browser's path under starvation: pages of 4096, 512 and 37 bytes, and every seventh turn; no item on every fifth ingress and admission turn; 1, 2, 3, 8, 16, 17 and 64 items per cleanup turn with the fuel taken at a step boundary; standstill limit; same counts and composite as an undisturbed paged load. It adds `semio-framework-hash` to the mounted test crate. The browser's command-backed pages are not driven; this is the folder pages' door into the same receiver.

## The browser's door, and CAD (read on l1, 2026-12-24)

- **Command 34** is `PollDocumentArchiveLoad`, the status poll. The load itself is command 32, `LoadDocumentArchive`, sent by `ArchiveTransfer.load` with the whole Pack and SPR; the wire cuts the command into 4,096-byte pages.
- **Which owner it gets:** the guest decode builds paged parent storage only when a parent field exceeds 1,048,576 bytes (`ARCHIVE_PARENT_CONTIGUOUS_MAXIMUM_BYTES`). Below that the load takes `begin_document_archive_load`, without a paged receiver.
- **What that implies for the stall:** `phase=HydrateParent` with no hydration can persist, by reading, only in the paged branch (the whole branch builds the hydration on its first turn). So the Demo in the browser should carry a field over 1 MiB. **Not verified**: the Demo's sizes were never measured; `demo_load_command_survives_…` prints them and which door it takes.
- **CAD:** its receiver is the framework's `ValidatedSnapshotRecordReceiving<CadSnapshot>` itself (record type = snapshot type). Raster's record type is `RasterNativeDocument`, which needs the transform into `RasterSnapshot`. Whether CAD's Demo loads in a browser through this receiver: not checked, and nothing I read says its Demo is large enough to reach it.
- **Replacing Raster's receiver with the default** (`WholePackReceiver`) is possible but decodes a Pack of over 1 MiB in one step, against the bounded-turn rule. Not proposed until the law shows the fault is in Raster's transform.

## `demo-load-command-sweep.patch` (on l1 after the paged sweep; applies; not compiled, not run)
The Demo as the browser's command: wire pages, the reactor's retained decode (no item on every fifth turn), admission by the owner the decode chose, polls, a body paint every third cleanup turn, and 1–64 items per cleanup turn with fuel cut at step boundaries. It does not send other commands (surface visible, focus) through a reactor; the paint stands in for them.

## Cause, from the mounted command sweep (content, 2026-12-24)
The Demo's Pack is 1,049,175 bytes, 599 over the paged threshold. With one item per cleanup pass the load ended `Fault at 209/210 … no progress for 0us` while the receiver was still working (`receiver=true ready=false idle=0`). `completed` moves for hydration work (`note_hydration_work`) but **not while the paged receiver reads the Pack**, so the status poll's ceiling of 64 unchanged answers (`DOCUMENT_ARCHIVE_WAIT_CEILING_POLLS`), and the 30 s wall, fire on a load that is progressing. Any document whose paged receiving takes more than 64 polls is refused; the larger the document, the surer. The `quantum-clipped-by-turn-limit` gate in the text is the ordinary end of a turn's copy budget.

`paged-receive-progress.patch`: a receiving turn that moved something of the receiver's own counts into `completed`; a refused or idle one does not, so a stuck receiver still faults. The sweeps compare "finished" and the composite instead of the two counts, which depend on how many turns the load took. Applied to l2; l1 by content; r6 takes the two framework files only. Not compiled.

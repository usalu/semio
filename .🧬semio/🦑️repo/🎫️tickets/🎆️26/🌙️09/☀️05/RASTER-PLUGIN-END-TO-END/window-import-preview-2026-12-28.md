# Window-owned import preview — 2026-12-28

Live-only change. The picker creates the window-owned entry before file reading, forwards read progress and combines transfer, pick supersession and preview-cancel signals. The thumbnail decoder preserves aspect ratio under either orientation by conservatively choosing a width which bounds either axis; extreme aspect ratios skip thumbnail decode. Its late decoded bitmap closes even after the transfer retires. The selected original and existing guest operation remain the authority for the import.

Mode windows supply shell reference and exact plugin/app/instance/window identity through context for primary and spawned windows. Paint2d subscribes to that same entry, projects its preview with the camera, and shows one cancel/progress control. Once a newly visible image layer appears the stand-in retires, and failure/cancel retires it too. Existing view-scoped ownership replaces the disconnected page-global pending picture. The old Paint2d integration is adapted to exercise its real host with the current exact window store, another owner and layer arrival; it is not deleted.

Focused page suite: 59/59, run 20261228T082734103Z-85007-l082zl. Separate thumbnail size/disposal: 4/4, run 20261228T082713614Z-84325-swcnmn. The page run prints jsdom canvas-not-implemented diagnostics from the existing unrelated canvas cache test. Last stacking and data-attribute adjustments followed those runs. Real packed browser interaction, the actual mode-window provider routing and cross-browser EXIF thumbnails remain unverified. R10 bundle was not modified.

## Final focused rerun

After the overlay stacking and data-attribute edits, page-focused run 20261228T083222919Z-93713-4x1v7c passed 61 tests in 7 files, including real mounted Paint2d, import cancellation, and oversized picture cases. The pre-existing jsdom canvas-not-implemented diagnostics still print; the run exits zero. Separate pending-size and pending-window run 20261228T083222921Z-93714-sjiged passed 4 tests in 2 files. These are source tests; neither verifies a packaged browser.

SHA-256 of live production sources after the rerun, paths relative to renderer/engine/🧱️elements:

- `🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts`: `70a1097585fc5edfb9f262e0d690b5e6ff4cd11da34784b7f11f9ee293c10c2a`
- `🏛️ShellHost/📋️panel-hosting/🟠️mode-windows/🟦️.tsx`: `14ec6ebf2fcb38e704277eeb5e95d3dca6e4c20d0ed4e527e06d356b2a02c320`
- `🛠️ShellHelpers/🫥️pending-picture/🟦️.ts`: `518f9957755b251c64af629174bebb80b00cff87f3c8ff84d324b59b8b6c9f32`
- `🛠️ShellHelpers/🫥️pending-picture/🟦️.tsx`: `d970cdf90610ce6c767071787689ca03ae1f525101ff28f6d2755d114ca2870b`
- `🖌️Paint2dHost/🟦️.tsx`: `a3ae75ae63c62650309d824b28f8176e6c3a4defa1e6488317193fd63a248550`

Browser acceptance still needs actual mode-window provider routing, trusted cancellation during the read and after admission, another-window isolation, canvas placement and retirement, portrait/EXIF thumbnails and exact import pixels. R10 B remained untouched.

## Frozen B staging preflight

Read-only source comparison; no build or modification to B. The five hashed files above plus ShellHost/⚡️host-effects/🟦️.ts form the six preview call-site and implementation files. B lacks the new pending-picture/🟦️.tsx entirely. B host-effects invokes applyRequestFileOpenEffect without originWindow, while live passes activeWindowIdRef.current; overlaying document-load-effects alone would prevent the window-owned preview from finding a target. B Paint2dHost still mounts the page-global Paint2dPendingImports; the live host replaces that mount with the window-owned projection. Both simultaneously would duplicate UI and ownership.

A whole live document-load-effects overlay does not link to B: B media-import/🟦️.ts lacks reserveImportPickV1, beginReservedImportPickV1, awaitImportPickTerminalV1 and importChunkCompletesFileV1, and B has no ShellHost/🪟️spawned-program/document-owner.ts. Live also changed the media-import importOpenedFilesV1 batch contract. Static import-name checks are not a complete type or transitive API proof. Live picture-limit/🟦️.ts differs from B and changes the fitted extent and scaled result to File | undefined; the corresponding live caller handles the undefined case. Stage that pair together if taking the oversized fix.

Smallest safe private staging: take the exact originWindow call-site hunk in host-effects; add the live pending-picture TSX, bounded decoder change in pending-picture TS, exact target providers in mode-windows for primary and spawned windows, and replace the old global Paint2d preview mount with the live context-based mount and layer-arrival tracking. Reconcile the current document-load-effects import/read/cancel changes against B rather than assuming whole-file equivalence. If staging the whole current live import implementation, include the live media-import contract and missing document-owner module, then verify all downstream callers and the current original-source/actor contracts on the private cut. Include picture-limit and its matching caller and tests together. Preserve the archive-length guard and presentArchive/importOutcome behavior: import-outcome and import-landing helpers are byte-identical across live and B, and presentArchive currently matches. Recheck exact source parity at staging time because this is a shared worktree.

Generic multi-file chooser and scoped transaction protocol are distinct. Live and frozen R9 Raster import-png/🦀️.rs:18 both emit RequestFileOpen multiple: false; the generic multiple:true batch-selection improvement is not exposed by that Raster File > Import action. The live scoped pick path only activates for a declared importPickBegin action, which is not present in the scanned live or frozen Raster source. A frontend-only staging therefore must not be advertised as enabling either Raster multi-select or the scoped transaction. An R10 native component may differ and must be checked from its own descriptor and exact source.

After a private build, run import/cancel during read and after admission, repeated picks, distinct windows and spawned owners, scaled oversized file, failed decode and full-resolution pixel assertions, Paint2d layer arrival, archive comparison/unchanged refusal, plus actual browser event/hit-testing and bounded portrait/EXIF preview. No packed validation was run here.

## B private cut staging

Staged window preview with the existing unscoped import and its batch and archive paths; no frontend build or publication. B uses its existing paint2dPixelLayerIdsV1 for layer retirement. The no-window case retains the existing cancellation notice fallback. Focused B suite passed 52/52 in 5 files (20261228T084721120Z-19997-r7sjr9), with known jsdom canvas diagnostics; pending-size and pending-window tests passed 4/4 (20261228T084737837Z-20564-ijznoh). The first run failed on stale pre-migration mocks and a missing fixture; both were updated before the green run. Browser validation remains required.

B production SHA-256, relative to renderer/engine/🧱️elements:

- `🏛️ShellHost/⚡️host-effects/🟦️.ts`: `ea4a0c28ccd81228ccae4b5e54d379579a56e3c7a32d386c6c95c47bfd014e5b`
- `🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts`: `4737cd16f48d48fb94af12117f6d2619de89dc941331e93aa799b7afda45b5f9`
- `🏛️ShellHost/📋️panel-hosting/🟠️mode-windows/🟦️.tsx`: `ecd23ea7afd652e24303d57c58f3a72b37f9d373e3e637a041d81ddbc814ed9b`
- `🛠️ShellHelpers/🫥️pending-picture/🟦️.ts`: `518f9957755b251c64af629174bebb80b00cff87f3c8ff84d324b59b8b6c9f32`
- `🛠️ShellHelpers/🫥️pending-picture/🟦️.tsx`: `d970cdf90610ce6c767071787689ca03ae1f525101ff28f6d2755d114ca2870b`
- `🛠️ShellHelpers/📐️picture-limit/🟦️.ts`: `300366e15575bb19f3b4d00b49602187738063e00d36faa2fbfd9870485905a5`
- `🖌️Paint2dHost/🟦️.tsx`: `684bf2922c973603a30811a4ea131db32f0d53f319a71ba5df7abad292659873`

## R11 import cancel label

Packed run 20261228T085220199Z-31059-8fgees showed previews but timed out on the existing accessible Cancel import button. Restored Cancel import / Import abbrechen in live and B. Mounted chip tests check the exact accessible name and a click that invokes only the owning window once; both language cases failed before the change (20261228T085644802Z-40444-52azqp), and passed 3/3 in B (20261228T085713291Z-41600-suxx1b) and live (20261228T085727445Z-42142-2uyqwu). No new pack or browser run was performed.

## R11 exact-slot cancellation

Packed 20261228T090349431Z-56206-k09rcv clicked the visible cancel, but a third layer landed. The window store dropped its exact slot and then conditioned its captured abort on current(), allowing a focus/owner transition to hide the control without aborting. The mounted owner-transition regression failed red in 20261228T090629887Z-61783-2r0bzj and passed 4/4 in live 20261228T090730368Z-63949-morfbk and B 20261228T090730368Z-63948-j4jxxv after making the exact slot cancellation unconditional. Slot identity still rejects a superseded control and the fixture checks another window is unaffected.

A remaining separate risk needs runtime attribution: the admitted-operation task checks current() before admitting and before cancel dispatch, and the B browser-actor dispatch path does not install an abort listener for a started typed operation. The packed run did not record the owner transition, path, admission or cancel receipt, so it does not prove which of these paths produced the third layer. The exact-slot fix is validated but the packed cancellation behavior remains unverified. A new pack must trace select/read, dispatch admission, owner token, abort, cancel request and exact terminal receipt without image bytes before inferring the cause. No browser assertion was changed.

## Progress coalescing

The active window-owned preview originally published on each whole-percent transfer increase. The earlier global preview limited redraws to one per 100 ms. The current window-owned control now shows the first update immediately, coalesces intermediate display updates within 100 ms, and shows completion immediately. It preserves monotonic progress and drops queued updates when the slot is replaced or closed. The mounted red test `20261228T095056975Z-63355-dcqgdc` saw 40% published immediately after 10%. The mounted suite passed 3/3 in `20261228T095139221Z-64798-jo685b`. The expanded replacement-slot and timer-cleanup case passed `20261228T095234926Z-67010-j6x46f`. This is live source only. The licensed candidate currently under acceptance predates the coalescing change.

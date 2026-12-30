# Raster pending blank preview allocation

The frozen source created a whole-layer transparent RGBA array in `shownPicture` on every lookup for an unkeyed layer. `drawHeld` looked it up even when a pending buffer already owned the base; settlement looked it up even when the picture key did not change. At 2000×2000, each unused array is 16,000,000 bytes. This is an edit-preview path, not a measured startup cost.

The live-only change is confined to `🖌️Paint2dHost/✍️editing/🟦️.tsx`: a memoized lazy blank-picture getter materializes pixels only when the pending manager actually needs them, and the stroke base resolver checks the waiting layer first. A changed picture key still materializes the correct transparent base and existing redraw behavior remains intact. No pending-layer or image-transport production files changed. At this initial stage, the first genuinely needed blank was still allocated before the manager's budget check; the follow-up below addresses that boundary.

The language-neutral fixture `✍️editing/🧪️tests/pending-blank.json` and owner/manager regression `pending-blank.test.ts` count real allocator calls and cover pixel and mask targets, waiting-buffer reuse, repeated unchanged settlement, the keyed-to-blank transition, pixel/alpha stroke outputs and an independent Sharp PNG round-trip of the transparent base. Red was the missing owner export (20261228T134744258Z-76960-vlzsmy); final green 2 tests / 32 assertions (20261228T134926000Z-80078-uwdhm6). Existing full pending-layer suite passed 4 tests / 345 assertions (20261228T134841274Z-78747-usuqus). These are owner-level tests, not mounted browser acceptance; no actual process-memory saving has been measured.

No frozen B or Pages edits, browser or production build were made.

The preview-specific hunks and owner tests were then mirrored to the frozen successor. The two tests passed there with 32 assertions in 20261228T135024216Z-81615-o6j5ux.

## Pre-admission follow-up

`PendingLayers.admits` now owns the same byte-budget calculation used by `add`. The blank-picture descriptor exposes its required length without constructing pixels, so the real stroke-base owner asks the pending manager before materializing a new blank. A rejected base returns the same null path that triggers the existing alternative preview; a waiting buffer still wins and a key change on an already-owned layer can redraw normally. The check and subsequent `add` run synchronously, and `add` repeats the same authoritative check.

The language-neutral fixture now tests just below and exactly at the budget for pixel and mask layers, with an instrumented allocator proving zero allocations on refusal. A second test fills the shared budget with two waiting layers, verifies the third is refused without allocation or eviction, and confirms an existing owner remains reusable. The case failed before the change (20261228T135340297Z-85638-oqrxbe); final owner tests passed 4 / 53 (20261228T135422213Z-86463-8vnwhr), and existing manager tests passed 4 / 345 (20261228T135428484Z-86624-fmtdl0). Sharp still independently validates transparent RGBA in the existing test.

The existing budget counts pending drawn buffer bytes; it is not a bound on total base, redraw, decoded image or canvas memory. This change does not claim a whole-process memory bound or measured runtime improvement. No frozen B/Pages edit or browser/build occurred.

The pre-admission improvement was also moved into the frozen successor. All four focused owner tests and 53 assertions passed (20261228T135906921Z-91948-nx38fg).

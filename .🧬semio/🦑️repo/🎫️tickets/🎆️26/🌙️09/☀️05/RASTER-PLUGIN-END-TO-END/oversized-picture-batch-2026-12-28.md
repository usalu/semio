# Oversized pictures in a multi-file selection

The staged Raster descriptor routes its file picker through `importPngFile`. The desktop host handled an oversized file by offering a resize and then sending only the resized file. A double click could admit the same picture twice. No resize transfer was visible while the codec was running.

The host now replaces the accepted file at its original index and sends the selection through the normal importer. The offer is single-use. The resize has a cancellable transfer, and abort checks before decode and after encode prevent a cancelled result from opening. The decoder closes on success, failure, and cancellation after acquisition.

The JSON cases assert order and a single dispatch per selected file, the German resize offer, transfer registration while encoding is still pending, and an informational cancellation with zero dispatches. The adjacent sizing tests exercise actual compressed picture headers and compare behavior with Sharp.

- Red isolated frontend snapshot, `20261228T080801327Z-45775-vejkkw`. The old path dispatched only two copies of the large file and registered no resize before encoding.
- Green isolated frontend snapshot, `20261228T080840820Z-47111-g41wgb`. Two files and all 19 tests passed.
- Green live tree, `20261228T080854982Z-47606-a3ck37`. Two files and all 19 tests passed after the independent missing Scrollable focus module was implemented. The mounted focus suite passed all four cases, including sticky-band padding changes, in `20261228T080900509Z-47762-lep9a7`.

This source change was made after the current packed startup and Merge Down proof was built. It still needs coverage in the next packed release.


The broader live renderer run `20261228T081309041Z-56894-knrltr` exposed four additional regressions. The unchanged-document import test passed a genuine archive to the chooser, which encoded it and sent bytes to a structured-archive comparison. Passing the validated archive to the existing comparison fixes the type mismatch and removes an unnecessary whole-archive copy. The changed and unchanged tests passed in `20261228T081514886Z-61501-yd4r08`. The two early read-cancel failures and pending-preview renderer failure are tracked separately under the window-scoped preview work.


A later case accepts two successive size offers and checks that no file is dispatched early, both replacements are accepted, and the complete original order is used. Both focused live suites passed all 20 tests in `20261228T082214028Z-75851-tltok8`. The current release gate includes the picker fix, and this newest regression was run on the live source.


## Resizes below the encoder's minimum byte extent

With an input byte limit smaller than a one-pixel image, the previous loop returned the still-oversized encoded file and the chooser offered another resize. The helper now returns no candidate when even 1 × 1 cannot fit. The caller reports the existing localized size refusal once and does not dispatch. A Sharp-generated PNG verifies that the fixture is genuinely over the limit at 1 × 1, and the chooser test confirms there is no second offer. Both cases failed on the previous code in `20261228T082939926Z-88943-j6ufsf`. Both focused suites passed all 22 tests in `20261228T083014565Z-89933-apbu9g`. This extra edge case was fixed in live source after the current Pages validation build was frozen.


## Raster UI scope

The exact frozen and live Rust `importPng` command both send `multiple: false`. The real Raster picker uses the same generic size offer and cancellation path for a single file. The ordered batch behavior is covered in the generic host with an app that enables multiple selection. The frozen Raster app does not expose it. The optional `importPickBegin` protocol is a separate transaction mechanism and is also absent from the current Raster component. A future Raster multi-file chooser should admit, read and send bounded files incrementally with one cancellable owner. The current generic bounded reader accumulates all admitted data URLs, and simply changing the command flag would enable an unbounded total source allocation.

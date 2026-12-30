# Base release runtime check — December 28

The Pages checkout at `/Users/ueli/Documents/sourcing.semio-tech.com` contains the runnable shell and plugin modules. The existing `pages-smoke.mjs` fixture serves the exact inventory over a local static origin and checks both locales, curation, undo/redo, archive, filtering, preview paint and orbit, viewer mode, warm and offline reload, document rename/duplicate/delete/undo/open, stock details and CSV export/import including invalid-row refusal. It also checks native 404 entry. It does not claim full catalogue verification without the catalogue option.

The smoke command `repo tools exec bun -- <ticket>/pages-smoke.mjs /Users/ueli/Documents/sourcing.semio-tech.com` is queued under the machine capacity gate and has not yet started. Blocker `g1-m06-337` records the capacity wait. No browser journey result can be inferred from queue admission.

The previous startup audit’s N×C Pool count scan is no longer present in current source: `pool-table/🦀️.rs` constructs `CuratedCounts` once in `render` and shares it with stock selection, curated sorting and row projection. This observation is source inspection only and does not establish that the Pages artifact contains this change.

## Runtime source reconciliation

Panel now passes its root ref to the keyboard-open hook and does not assign that void hook result as an event handler. The world viewport store imports its auto-fit type outside its module comment. The current scene-lanes source already includes the previously missing unacknowledged-camera field.

The storage-limit notice now uses the controller snapshot for export availability and calls its actual no-argument revert. Export bindings have exact cleanup ownership, and the command binding only exposes export when a matching command exists. The previous suffix-based outbox deletion lacked user, writer and blob ownership; it was removed. An unowned shared-document revert now fails visibly without deleting records. Completing revert requires an owner-fenced outbox operation with blob retirement. Acknowledging a replay warning only dismisses the notice.

The controller now keeps per-owner refusal records by exact program object, instance and document, restores formatted export dispatch and clears only a matching close. Browser document replacement also aborts and reattaches the existing document if its current archive is refused. The existing per-owner tests remain unchanged. The safety fixture passed three tests on snapshot ffda77f87c18, which predates the lifecycle change. A fresh safety, lifecycle and Panel run and targeted typecheck are pending.

The base smoke was cancelled after more than 400 seconds in capacity admission without launching Chromium; the existing blocker records the admission failure.

The fresh three-suite MCP request timed out after 300 seconds without a result while waiting for capacity. A CLI `repo test-file` retry is queued without the MCP transport deadline. The targeted managed typecheck was cancelled while waiting for a 7390 MB compiler reservation. A second base smoke is queued under the normal 1024 MB admission; the host reported pressure and swap recovery.

## Base-site smoke result

The second normal-capacity attempt ran against staged site 8c25976c3179ded0. English curation, preview/viewer interaction, warm reload and offline reload reached the retained curated row; offline reload took 5,938 ms. The run failed when the document-library search expected `documents.show` after offline reload: the command was absent for five seconds. No page errors or failed HTTP requests were captured. It stopped before CSV/details, German, or full catalogue coverage. Current source only advertises that command when its library host is bound and `unstored` is false; the observation does not identify which condition failed in this older artifact. Run `20261228T025759991Z-20869-zp4z32`.

The CLI retry passed all three suites on snapshot d53451c4f3fe, with all 537 files read unchanged on the live tree: storage lifecycle 3 tests/22 assertions, storage safety 3 tests/12 assertions, and Panel component 7 tests. Run `20261228T030255452Z-32975-olubyz`. These do not independently exercise the full document-switch integration or the staged Pages artifact.

The staged runtime JavaScript contains the command-item data attribute but not the literal `documents.show` or the English/German document-library title; no other staged JavaScript contains `documents.show`. This supports absent current menu wiring in the staged bundle, though static string inspection alone cannot exclude encoded or generated construction.

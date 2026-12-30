# Document library duplicate cancellation

Duplicate now exposes Cancel and passes the operation AbortSignal to the browser library. A cancellation rejection ends quietly, a non-cancellation failure still reports an alert even after an abort request, and a successful commit is listed and focused even if the request arrived too late. Rename, remove, restore and purge remain atomic and do not present a cancellation action.

The language-neutral fixture covers cancelled, committed and failed outcomes after an abort request, with SQLite independently checking the expected visible outcomes. Mounted tests use controlled asynchronous library doubles and also cover an atomic removal. Before the UI change all three duplicate cases failed because no signal was passed.

Validation: the change-cancel, row-navigation, rename-composition and purge-focus suites passed 11/11 across four files. The browser library's cooperative cancellation implementation is separately owned and must be integrated and tested against actual storage. Run: repo tools exec --light vitest -- run --maxWorkers 1 --config '<ticket>/draw-change-cancel-vitest-dec30.mjs' --configLoader native, with SEMIO_TICKET_DIR set to this ticket.

After the shared storage signal port landed, the six-file mounted integration suite passed 80/80 tests (run 20261230T023932755Z-56204-sv0n15). Normal duplication uses the actual memory store; the UI abort and commit-boundary cases use controlled library doubles. Shell wiring passes the actual blob store through browserLibraryBlobsV1, whose hold and acknowledge methods are direct forwards and whose pin forwards options. This is source inspection and mounted-memory evidence, not a live IndexedDB/device cancellation run.

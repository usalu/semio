# Store-backed document library integration

Ran the actual mounted DocumentLibrary suite against the in-memory browser store, alongside thumbnail and targeted interaction suites. Initial 79-test run had 22 failures, chiefly because the then-current memory record-store transaction lacked page. After the shared page implementation landed, the next run passed 77/79.

The two remaining failures were a real saved-file import crash because browser-store library references a missing schema ContainerLength definition, and a mounted test's no-blob acknowledgement double that returned no receipt. The latter was updated to report zero released and zero retained; its real-store attachment-refusal cleanup test then passed. The import defect was reported to the storage owner.

The mounted suite also exposed a focus regression in delayed rename after UI focus was deferred: the user could move focus elsewhere and then have it taken back. The existing neutral/Ajv/SQLite test was updated to wait for the non-cancellable operation's Working status; it reproduced that failure and now passes both stay and move cases. Four separate focused UI suites also passed 10/10.

Run: repo tools exec --light vitest -- run --maxWorkers 1 --config '<ticket>/draw-library-store-integration-vitest-dec30.mjs' --configLoader native, with SEMIO_TICKET_DIR set to this ticket. This is mounted jsdom plus an actual in-memory store, not live browser persistence.

After the shared schema definitions and no-blob acknowledgement fixture landed, the exact six-file run passed 78/79. Saved-file import and attach-refusal cleanup passed. The remaining preview test exposed a live contract mismatch: browser-store library still declares and returns raw thumbnail bytes, while the component reads revisioned {bytes, revision}. The component catches the resulting failure and shows no preview. Reported to the storage owner; this run is not green.

After the shared library returned revisioned thumbnails, the exact single-worker rerun passed all 79 tests across all six files (run 20261230T023426782Z-65618-u7e2s2). This includes the real memory-store preview publication, saved-file import and attachment-refusal cleanup cases.

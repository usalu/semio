# Library protection result contract

The current tab protection contract returns done after a successful protected mutation. The library still compared the result with complete: removal or purge could commit and then be reported as unavailable, with the expected Undo or completion state missing.

The shared library comparisons now use done for both actions; the production change appeared in the shared tree during the test run and was preserved. Mounted UI doubles were aligned to that single contract. A new neutral fixture and actual memory-store/tab-protection regression was red before the change, then exercised removal, Undo visibility and permanent purge without a false alert; SQLite independently specifies the final empty lists.

Validation: the full mounted library and adjacent suites passed 90/90 across seven files. Run: repo tools exec --light vitest -- run --maxWorkers 1 --config '<ticket>/draw-copy-name-vitest-dec30.mjs' --configLoader native, with SEMIO_TICKET_DIR set to this ticket. Lock behavior is simulated in this mounted run; it is not a real multi-tab browser test.

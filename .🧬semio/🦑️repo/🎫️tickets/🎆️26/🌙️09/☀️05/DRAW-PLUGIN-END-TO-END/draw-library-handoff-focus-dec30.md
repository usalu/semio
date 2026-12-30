# Focus during file handoff

When a user had focused Cancel during file preparation, entering the non-cancellable save-picker or portable-import stage removed that button and dropped keyboard focus to the document body. The mounted real-memory-library tests reproduced this in both paths.

If Cancel owns focus at handoff, the library now moves focus to the existing Working status, then restores the initiating control on completion only if the user has not moved focus elsewhere. The neutral fixture covers save and import with and without subsequent focus movement; SQLite independently specifies the final target. Picker and shell import ports are controlled doubles.

Validation: the full mounted library and adjacent suites passed 99/99 across seven files. Run: repo tools exec --light vitest -- run --maxWorkers 1 --config '<ticket>/draw-copy-name-vitest-dec30.mjs' --configLoader native, with SEMIO_TICKET_DIR set to this ticket. This is jsdom/in-memory storage, not a native picker test.

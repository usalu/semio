# Document library row navigation during rename

When a document row was in rename mode, the name input replaced its Open button. Arrow navigation from the Open column of another row nevertheless targeted the missing button, leaving keyboard focus on the original row while changing the roving row. The mounted Open-column case failed before the fix; navigation in the Duplicate column already worked.

Vertical navigation now focuses the existing name input when the destination row is being renamed, preserving the draft; other columns retain their existing targets. The language-neutral fixture covers both columns and an independent SQLite query gives expected targets. The test mounts the real component with an explicit library lifecycle double; it does not exercise browser persistence or a physical keyboard.

Validation: row navigation, rename-composition and purge-focus suites passed 7/7 across three files. Run: repo tools exec --light vitest -- run --maxWorkers 1 --config '<ticket>/draw-rename-row-navigation-vitest-dec30.mjs' --configLoader native, with SEMIO_TICKET_DIR set to this ticket.

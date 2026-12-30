# Browser overlay path preflight

The overlay now streams the authenticated bounded checkout receipt and checks projected copied file and link paths before starting the copy. Progress and cancellation use the existing preflight owner, and its receipt digest is verified. The inclusive 256-unit guard still runs in the actual copy; the early receipt does not enumerate physical empty directories, excluded machine state, or unrecorded physical entries. No extra filesystem traversal was added.

The real-cut regression first failed because the 257-unit entry created a partial output before refusal (run 20261229T190111452Z-10326-2d5cdl). After the change, run 20261229T190259527Z-20439-17pl86 passed two tests and ten assertions: successful real overlay copy, refusal before any output for the 257-unit receipt path, and fixture-driven 256 boundary cases compared to SQLite. No large build was run.

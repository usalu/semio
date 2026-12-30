# Graph test fixtures and memo lookup

Restored four missing portable fixtures: pinned observation rows, memo lookup branches, heavy-owner concurrency and retained snapshot namespaces. The memo lookup test initially expected one materialization of a trusted entry but observed two. `🏗️build/🕸️graph/📥️load/🟦️.ts` now retains the single row array for the whole lookup, including verification and fallback.

The focused run passed: 5 tests, 64 assertions across four files, including SQLite oracles. No native build ran.

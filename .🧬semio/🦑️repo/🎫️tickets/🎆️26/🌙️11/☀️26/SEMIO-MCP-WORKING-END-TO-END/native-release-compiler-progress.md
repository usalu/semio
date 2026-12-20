# Native Release Compiler Progress

The managed native build imported a release progress owner absent from the diagnostics module. The owner now counts actual Cargo artifact records with boolean `fresh` values, reports reuse, bounds intermediate progress to the first record and at most one per second, and reports final totals. The policy and bilingual labels are schema-owned. The same module's machine-record predicate also required its missing diagnostics schema data; the existing artifact and build-script reason set has been restored.

Before the repair the focused suites reported the missing release schema and five runtime predicate failures. After the repair, all three focused Bun suites passed: 15 tests, 382 assertions. These include SQLite-derived count expectations, English and German output, and a 200-record burst. No Cargo build was started.

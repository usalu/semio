# DIN archive, schema and trace verification

The combined lightweight Bun checks used source snapshot sha256 `ea1c71497dac`. DIN 16798 SQLite archive passed 63/63 tests, specification trace passed 2/2 tests (including all 54 DIN trace IDs), and the DIN handcrafted bilingual suite passed 1/1 test.

The broad cross-standard schema-sync suite passed 2 tests and failed 2 because of existing EN 1993, EN 1997 and EN 1998 schema/twin drift: 39 schema mismatches and 42 twin discrepancies. The failure output did not identify DIN 16798. These unrelated shared areas were not changed.

The shared catalogue now presents an out-of-scope trace row as outside project scope in English and German, retaining its edition, source and localized reason in the detail. A focused native regression covers both languages; the sole managed native build lane is running separately, so this test has not yet been executed. Rustfmt parsed the edited source; its check reports the file’s existing formatting differences.

The mounted browser suite requires a served DIN editor and does not provide a running origin in this check. Existing mounted hourly tests exercise localized evidence editing; a new mounted acceptance case remains subject to a served editor and should not be claimed as executed.

The full independent trace verifier subsequently found the DIN Rust twin stale. The owning renderer’s only difference was its generated documented count, 53 to 54; regeneration was guarded against any other change. With the requested Python dependency path and bytecode disabled, verifier run 20261213T180840563Z-85668-ni8wss passed all 15 families, including DIN 16798 with 54 rows.

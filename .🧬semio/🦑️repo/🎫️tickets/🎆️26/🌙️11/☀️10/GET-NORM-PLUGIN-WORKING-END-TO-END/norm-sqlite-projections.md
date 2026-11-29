# Norm SQLite projections

| Family | Authored tables | Widest table | Independent TypeScript SQLite tests |
| --- | ---: | ---: | ---: |
| EN 1991 | 40 | 192 | 43 passed |
| EN 1992 | 22 | 63 | 10 passed |
| EN 1993 | 44 | 174 | 38 passed |
| EN 1994 | 15 | 68 | 21 passed |
| EN 1996 | 18 | 108 | 58 passed |
| EN 1998 | 31 | 98 | 30 passed |

SQLite's own schema introspection established the table and column counts. The EN 1996 runtime failure, its available reproduction and the wall projection correction are detailed [separately](en1996-sqlite-admission.md).

The EN 1991 native record projection now reads the actual floor-through-derailment collection slots, includes bridge curve radius, decodes the fire occupancy enum and counts all 35 top-level collections. EN 1993 exposed drift in 26 top-level steel projections, affecting enum fields, new scalars and their ordinal positions. The steel document now reads reliability class from field 29, counts the collections following it and preserves bridge fatigue consequence through SQLite writes and reads. The typed and borrowed steel projection audit checks scalar order against the model and queries SQLite for the authored column count. The EN 1994 borrowed writer now decodes the native enum ordinals, includes the steel root radius and counts stud rows.

The registration tests use the actual owning plugin package for each affected family. The EN 1992 and EN 1993 float tests now set every binary64 value in the typed fixture, keeping integers unchanged, and check all words against independent SQLite. Native Rust executions are tracked separately from the TypeScript counts above.

Fresh native Rust models for all six families restored the fixture through SQLite, text and binary under the independently measured limits and rejected one fewer table or column. The EN 1996 run also covered an edited wall and seismic load case.

The full native sweep exposed two additional borrowed decoders treating enum ordinals as strings. EN 1990 now recovers the design structure, supervision, inspection, permanent actions, probability distributions and factor overrides. EN 1997 recovers the design approach and situation, geotechnical material and test types, investigation kind and characteristic parameter basis. Both current models passed relational, binary and text reconstruction with exact SQLite table, column and schema-byte limits. Each rejected one below each limit.

All 15 families passed the native model round trip through SQLite, text and binary on their neutral fixtures. The nine remaining families were also checked against SQLite’s exact stored schema byte count. ISO 16757 previously accepted one schema byte below the required extent in native decoding. Both native directions now enforce the 16,795 bytes measured independently from SQLite. Permanent Rust and Bun regressions share that fixture. Independent Bun suites passed 20 tests for EN 1990, 9 for EN 1997 and 28 for ISO 16757.

The complete EN 1996 native artifact root passed all 42 tests, including all 15 SQLite tests covering actual package declarations, erased codecs, independent cell edits and cancellation. The host ran the unoptimised async registry test with a 32 MiB test-thread stack and the real package manifest directory.

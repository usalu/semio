# Retained Cargo and Tool Inventory TOML Pins

Cargo reads only the toolchain table's channel string. Tool inventory reads the selected table path and direct key, including an empty string when present. Both use the same portable TOML parser for quoted names, comments, escaped values, dotted assignments and parse errors. The portable parser's general date/time outputs retain their existing representation. Its typed read distinguishes unquoted local dates and times from strings.

The original readers returned beta for Cargo and null for tool inventory when another table had a channel and the annotated toolchain table quoted its channel key. The retained routes now return nightly with the host triple for Cargo and the exact nightly string for the inventory. Missing, malformed and wrongly typed values produce null.

The maintained suites passed 19 tests with one Windows-only batch smoke skipped on macOS, with 7,897 assertions. The tests compared 14 Cargo channels and 6 inventory field selections with Python tomllib. The portable TOML corpus and repository manifest comparison passed 456 assertions against the existing independent oracle. A direct Node strip-only check passed eight typed-read and compatibility cases. The scoped strict TypeScript compiler completed without diagnostics.

The full portable runtime suite passed 32 tests and reported two failing results from the repository-wide runtime-reference law, once within the initial suite and once through its Node self-rerun. The reported runtime references are in unrelated modules. The focused TOML checks ran clean in the same live source.

The [changed retained materials](retained-toml-pin-materials.txt) include three production TypeScript paths, the Python oracle and the maintained inventory test. The complete input checksums including both shared JSON corpora are recorded in the ticket generated routes at retained-toml-pin-materials.json.

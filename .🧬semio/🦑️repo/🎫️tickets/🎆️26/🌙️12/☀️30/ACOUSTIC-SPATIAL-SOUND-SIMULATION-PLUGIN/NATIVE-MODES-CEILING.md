# Native room modes ceiling

The native modes window now stores its 50–500 Hz integer ceiling in an independent window configuration, defaulting to 200 Hz. Its localized number control updates the window journal and reuses the bounded room-mode solver; summaries reflect the current ceiling.

The shared JSON fixture checks endpoints, out-of-range values and nonnumeric input against the window schema. Both Ajv and jsonschema independently matched every expected result in a Node REPL validation. Rust tests cover the same fixture, mutation validation, DSL round-trip, and changes to the computed result.

Repository test-file and formatter requests waited for host capacity and were cancelled; Rust compilation and the test runner remain unverified. The repository limits check reports the existing acoustic component crate exceeds its physical-byte and active-line budgets, requiring a crate split. Capacity blocker: g1-m21-800.

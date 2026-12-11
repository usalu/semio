# DIN/TS 4108-8 surface-humidity assessment

The DIN 4108 overview links the monitored-surface assessment from the moisture section in English and German. Adding it opens an empty evidence form. The assessment requires a surface identifier, a monitoring-record reference, and an attestation that the five daily totals cover consecutive complete days. Each total records hours strictly above 80% surface relative humidity.

The check reports a mould-exposure warning when every daily total reaches 12 hours. Complete evidence below that duration gives an informational result that preserves the higher-humidity caveat. Incomplete or invalid evidence leaves the basis unverified. The broader design and use clauses remain visible in the overview with their existing coverage status. [Source and interpretation](din4108-8-mould-duration-evidence-2026-12-10.md)

The Rust evaluator, SQLite comparison, and Draft 2020-12 JSON Schema agreed on all 11 shared examples. The native overview verifier passed for all 15 artifacts. DIN 4108 has 42 trace rows across four sections. The live editor regression exercises the empty state, a threshold warning, and the result after editing one day below the threshold.

The pressure tests now run through a dedicated Cargo integration target against the public checks API. The isolated Rust tests and SQLite comparison passed against the existing 28-case pressure fixture. This split keeps the production checks crate within the repository limit.

The native app build identified eight report types whose value derive and Serde casing disagreed. Both now use the existing camelCase serialization contract. The native app and TypeScript checks are still running. The route suite passed seven source-level tests and skipped 41 cases that require a served Play instance, including the bilingual DIN 4108 assertion.

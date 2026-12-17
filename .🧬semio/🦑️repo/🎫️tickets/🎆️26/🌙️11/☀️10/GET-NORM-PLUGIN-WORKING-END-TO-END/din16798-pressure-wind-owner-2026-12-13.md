# DIN EN 16798 pressure test and site wind owners

The canonical pressure-test and site-wind schemas are represented as independent optional document records. Snapshot and aggregate Rust, JSON, GraphQL, Proto and TypeScript mirrors preserve both; invalid project drafts remain transportable and the canonical schemas separately judge admissibility.

Two document mutations independently replace or clear the records. Their edit routes are `envelopePressureTest` and `siteWind`; sparse diffs retain separate clear flags and support absorb, apply and inverse. Binary tags 64 and 65 and the text codec carry each complete record or null. Native named mutation/undo, SQLite and text/binary roundtrip cases are authored.

SQLite retains each record in its own singleton table with exact IEEE sidecars. Independent SQLite/AJV/TypeScript suite passed 33 tests and 200 assertions (`20261213T050150614Z-5874-wmevw2`), including a physical-invalid draft with exact IEEE NaN retention. Rustfmt parsed the native source (`20261213T050000722Z-4613-3pc0vk`). No native build was submitted while framework repair occupied the managed build; native type-check and named law execution remain pending.

153 snapshot and 72 sparse diff fixture before-images are retained in the ticket as `din16798-pressure-wind-fixture-preimages.json` and `din16798-diff-fixture-preimages.json`.

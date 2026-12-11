# Capacity Wait Diagnostics

The TypeScript wait renderer left the schema's lane and pressure-charge placeholders unfilled. Both TypeScript and Rust rendered the full requested booking as the need and used it for the unreachable warning, despite allowing a smaller initial minimum and, after the policy's existing condition, a lower floor.

Both renderers now display the effective minimum under the existing reachable-memory and elapsed-time floor activation rules, and only call a request unreachable when its eventual floor exceeds reachable memory. TypeScript fills the already-authored bilingual lane and charge messages. No capacity admission rule or policy number changed.

The shared minimum-wait JSON fixture covers 6553 MB wanted, 2304 MB minimum, 1536 MB floor, reachable memory above and below each threshold, and the timed floor. The TypeScript test compares need and unreachable decisions against SQLite and checks both languages, lane and charge. The unmodified implementation failed before the fix (run 20261211T051302255Z-97962-uzwg62); the focused live-path test passed 64 assertions (20261211T051457012Z-600-lwyj76). A Rust test consumes the same fixture; it was not run because this task forbids builds. The existing adapter suite did not register a test when invoked directly with Bun, so its zero-test result is not claimed as verification.

The first light test unexpectedly caused the repo launcher to start automatic background promotion while it selected a previously sealed implementation; no explicit promotion was requested.

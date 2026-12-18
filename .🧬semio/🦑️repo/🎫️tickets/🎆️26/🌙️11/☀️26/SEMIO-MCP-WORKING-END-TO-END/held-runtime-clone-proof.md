# Held Runtime Clone Proof

Extracted the existing strict checkout verification, digest and extra-file check, and bounded pinned dependency checks into verifyHeldRuntimeCloneV1. Both bound exec and playground consumers invoke it after their own parent selection and held snapshot checks. The function proves physical contents; it does not issue Original authority. CLI selection and channel protocol are unchanged.

The bootstrap test captures two actual small checkout snapshots and checks the accepted exact closure, wrong digest, and foreign snapshot against the portable physical.json case table and SQLite case oracle. The focused pinned Bun bootstrap suite passed: 7 tests, 34 assertions. No native build was started.

# Stdio Focused Verification — 4 December 2026

On the current Windows worktree, the standard `repo tools exec --light bun -- test` runner passed the Stdio preparation command contract and native receipt suite together: 12 tests, 120 assertions, no failures. The preparation contract checks declared production commands and Cargo recipes against independent SQLite and TOML implementations. The receipt suite checks schema validation against Ajv, Node SHA-256, native identity and factory selection cases.

The separate Semio conversion preparation contract passed one test and 23 assertions using the same runner. It checks the narrow preparation CLI generator contract. All three suites ran directly by explicit source path; no graph build or host reset was invoked. These are source-contract and receipt checks, not a real conversion, native compile, full composition publication, or proof of end-to-end Hub operation.

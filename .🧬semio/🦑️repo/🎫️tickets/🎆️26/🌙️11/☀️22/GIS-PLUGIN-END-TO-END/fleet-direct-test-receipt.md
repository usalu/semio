# Direct Fleet Test Receipt

The direct non-wire fleet command previously returned 0 for any completed transport, including a test-file result with zero passed rows and a skipped unverified Rust row. The focused injected worker regression reproduced this failure before the change.

The direct command now validates the existing test-file Result schema and succeeds only when at least one row passed and all rows passed without unverified requirements. Unverified results retain their structured output and produce exit code 1 without a done message. The wire path preserves its existing transport status. Other operations retain their existing handling.

The focused Bun suite passed 2 tests and 45 assertions. The neutral receipt vectors are also checked by an independent Ajv schema oracle. No native build was run.

The schema itself does not relate counters to rows or require any rows. A red test reproduced success for an empty row set with passed=1. The direct receipt now uses the canonical resolver for requested files, matches the requested and returned file sets, rejects duplicate file/mode/table/suite identities, and checks all counts against the canonical row counter. Multiple distinct suite rows for one file remain valid, as the normal router supports them. The focused suite passed 2 tests and 57 assertions, including missing paths and contradictory counts. The check does not independently reconstruct every worker suite route.

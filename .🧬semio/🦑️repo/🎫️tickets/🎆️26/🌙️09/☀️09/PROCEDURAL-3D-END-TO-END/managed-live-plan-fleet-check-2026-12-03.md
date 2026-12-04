# Managed live plan fleet check

The fleet operation catalogue declares `test-file` with capability `test` and arguments limited to test paths, `--json`, and `--bail`; it does not offer a test-name selector. The ticket test file includes the live singleton-plan assertion and four focused cases; its `repo test-file --dry-run --json` route is plain bun-test with a 300-second budget.

`repo fleet run --on any --memory=1536 test-file --json <ticket test>` exited 2 with `no worker could take the operation: test`, despite fleet status reporting available test-file slots. No remote test result was produced. `repo test-file --remote-only --json -- <ticket test>` waited at the edit-health gate for broken edits reported on g1-m16, g1-m11 and g1-m14; it was cancelled while waiting, before any test result. The live 13-owner assertion therefore remains unverified by this attempt.

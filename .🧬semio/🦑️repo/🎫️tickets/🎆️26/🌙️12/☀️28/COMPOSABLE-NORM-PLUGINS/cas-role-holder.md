# CAS role holder import

The local CAS guard imports `casRoleHolderV1` from partition, but the live partition had lost that export. Exact read-only fleet reads from g1-m01 and g1-server both returned partition SHA-256 `ad927f5df77765264178a15c4a38c29845786090777401468bd9e9df164990cf`, with a process identity import, holder-aware declaration and live-holder lookup. The local version separately added a writable-root guard. The partition now combines the peer role-holder implementation with the local write guard.

The role declaration renews an expiring record; no separate role release was found. Guard checks process start identity and liveness; role sizing still reads expiry. Existing focused tests for owner handover, live/dead owner and the writable-root restriction passed: run `20261229T151303538Z-27608-lpaeni`, 8 tests and 29 assertions. Direct live CAS guard import passed in `20261229T151324789Z-28395-3rxgex`.

The exact `repo limits --strict --json` check of the lifted store parent exited zero with two near-limit warnings and no over-limit rows. It ran the promoted snapshot `cadea8f7519b` and launched a background promotion, without emitting the earlier missing-export fallback; that result does not itself prove a new live snapshot was promoted.

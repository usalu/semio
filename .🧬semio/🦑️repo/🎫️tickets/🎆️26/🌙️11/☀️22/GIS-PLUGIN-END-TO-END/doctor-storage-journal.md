# Doctor: incompatible native storage journal

Incident 2026-12-14 17:37: `.cache/b/n/m/storage-events.jsonl` held a `namespace-created` event the current schema refuses; the build failed opaquely while `repo doctor --only=storage` reported ok.

## Changes
- Doctor facts: partition gets optional `journal` (`ok|incompatible|none`) and `journalLine` (schema, TS type).
- New rule `storage.journal-incompatible` (error, owner storage, automatic fix `repo doctor --fix --only=storage`, repair `storage-journals`), analysis, policy repair, fixture case 72 and oracle entry.
- Rust probe module `doctor/🔎️probes/💾️storage/📜️journal/🦀️.rs`: reads `m/storage-events.jsonl` of mounted/directory partitions, each line as exactly one closed event (serde plus closed-member check) and replays it with the journal crate. Repair retires the image: exclusive image lease tried once, live native-storage holders keep it, images below the mount are detached deepest first without force, then the partition directory is removed; leases image never. Dry run supported, progress and cancellation honoured.
- Build path: projection refusal is now typed `storage.native-storage-journal-line-refused`; `readCleanupJournal` raises typed `storage.native-storage-journal-incompatible` (names path, line, `repo doctor --fix --only=storage`); the stale-heal predicate keys on it; existing-journal replay is typed likewise. Removed the unused text `storage.unknown-native-cleanup-journal-bytes-retained`.
- Tests: shared vectors `journal/🧪️tests/🔣️.json` checked by Ajv and the TS projection (`🟦️.ts`) and by the Rust tests (`🦀️.rs`).

## Not verified
Rust (probe, analysis, tests, Cargo.toml/Cargo.lock dependency on `semio-framework-native-storage-journal`) was written without compiling, as instructed.

## Rust verification (coordinator, 2026-12-14 19:11)
`repo cargo --parallelism=1 -- test -p semio-framework-repo-doctor` (run `20261214T180522574Z-4865-mogkwt`): exit 0, oracle 8 passed / 0 failed (includes rendering parity with the TS oracle for the new `storage.journal-incompatible`, `storage.graph-retirement-refused` rules and the updated image-below-floor fix text). Still pending: `semio-framework-repo-cli` storage/retirement probe tests and the gateway-backend stdio owner tests.

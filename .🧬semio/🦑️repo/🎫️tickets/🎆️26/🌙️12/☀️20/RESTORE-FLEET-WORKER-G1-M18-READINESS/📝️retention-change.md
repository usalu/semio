# Conflict-Ledger Reclaim Change

Added the reclaim ledger schema and shared invalid-ledger vectors under the compaction domain. The TypeScript and Rust reclaim paths now require valid origin ledgers before scanning and recheck them after staging a batch, before deletion. A missing ledger is treated as absent; other read errors, invalid JSON, foreign origin and invalid required fields stop the reclaim. If the second check fails, the existing cleanup restores staged blobs. General conflict-listing behavior was not changed.

The initial targeted TypeScript test failed as expected before the change: reclaim resolved for malformed JSON. Afterward, the focused TypeScript blob and ledger selection passed 8 tests, including malformed, foreign, invalid record, read error, valid retained blob, damage during staging, existing reclaim and publication races. The fixture cases are also checked against the existing Ajv development dependency as an independent schema implementation.

The local repository Rust test route failed before executing a test because the installed repo binary has a stale Cargo contract. The background reinstall and native stage were already active and have not been restarted. A remote-only `test_file` Rust run (tool cell g13:1517) and a TypeScript typecheck (tool cell g13:1519) were submitted; poll those existing handles. Both were submitted before later edits to the Rust source and tests, so even a successful snapshot result must not be claimed to validate the final Rust content without confirming its inputs or rerunning. The Rust change is unverified until a current-source test succeeds.

This prevents deletion on the detected ledger failures; absent ledgers and concurrent changes still require the broader retention and reconciliation review. The live replica daemon was not restarted.

After adding cancellation and read-error cases, the focused TypeScript selection passed 9 tests. Current file digests for comparison with later snapshots:

- `🟦️.ts`: `c4f98505b196ae8c56050bef1d8d9e437a0b10c5c882b544dea7a600d731a191`
- `🦀️.rs`: `b75a1ed2b2c8a259437b8828ecc511b96e23004449d9c6450e088bffd305b8ee`
- `🧬️schema/🔣️.json`: `833699c01a548b3337f2b4cb5499c92b6bf72ec5d456c32fab68b015f21c82a1`
- `🧪️tests/🟦️.ts`: `0415758416c007c4e890a4beb8dacb443c3eb48ea112fc1d951f5c12daa11355`
- `🧪️tests/🦀️.rs`: `1dde64902b82f948834cc26dbf117613c7ba0529d9bb05150033fecffcca264b`
- `🧪️tests/🧫️fixtures/🛡️conflict-ledgers.json`: `ecdcea1b62a16649dfe69d727ba0c2bf0a844bbea70511f9f0e44f3dbb3ae16c`

The remote-only Rust test-file run finished without running a test: no idle machine was available, and it reported that four captured inputs changed while it ran. A fresh Rust test-file request permitting the repository to choose local or remote is running under tool cell g13:1548. The earlier typecheck remains under g13:1519; its snapshot predates later edits, so a successful result alone will not validate the current source.

The initial typecheck timed out at the tool boundary; its repo run `20261220T213155116Z-61259-kfx98r` was subsequently recorded cancelled with exit 130. A current-source typecheck has been submitted under tool cell g13:1557.

The fresh Rust test-file request also reached the 300-second tool timeout. The authoritative repo run `20261220T213617837Z-93859-n5864e` subsequently reported cancelled, exit 130; no Rust test result was obtained. The standalone Rust formatting/syntax probe also timed out before producing a result. The currently running native build and repo reinstall must finish before the local Cargo route can be retried; do not infer compilation success from the TypeScript tests.

The current-source typecheck also timed out and its repo run `20261220T213726189Z-4171-ypmpap` was recorded cancelled with exit 130. It produced no passing typecheck result. A separate local conflict-backup pass is running as session 50577 and must be polled; it reserves and holds new lost directories until the existing guard has time to acquire them.

A read-only Ajv validation of the present shared store found all 21 existing origin conflict ledgers satisfy the new reclaim schema and match their origin directory; g1-m20 and g1-m09 had no ledger. This is a point-in-time compatibility check, not a live compaction test or a guarantee about future ledgers.

Added a new-conflict-during-staging race case in both implementations. The first TypeScript attempt exposed a test-hook ordering mistake; after targeting the specific staged blob, all 10 selected TypeScript blob and ledger tests passed. Current file digests supersede the earlier list:

- `🟦️.ts`: `c4f98505b196ae8c56050bef1d8d9e437a0b10c5c882b544dea7a600d731a191`
- `🦀️.rs`: `b75a1ed2b2c8a259437b8828ecc511b96e23004449d9c6450e088bffd305b8ee`
- `🧬️schema/🔣️.json`: `833699c01a548b3337f2b4cb5499c92b6bf72ec5d456c32fab68b015f21c82a1`
- `🧪️tests/🟦️.ts`: `26ac2cd441a5b00726d69d141640a828e72a9dfab0c2c8208929bc2d3531cbc6`
- `🧪️tests/🦀️.rs`: `169058a4c0bb2676849def1886391971935ccd9b2451d9aaaf2469b15a63ab57`
- `🧪️tests/🧫️fixtures/🛡️conflict-ledgers.json`: `ecdcea1b62a16649dfe69d727ba0c2bf0a844bbea70511f9f0e44f3dbb3ae16c`

A further remote-only Rust test-file request (repo run `20261220T223638447Z-21062-zkle5l`, snapshot `eb7a32016d55`) ended exit 1 with `no-idle-machine`; no Rust test ran. The scheduler showed workers with headroom before submission, which did not prove eligibility or availability when dispatch occurred. The runner also reported one of 402 input files changed during the run, so the snapshot result would not by itself establish the live tree. Current Rust source and test SHA-256 values observed during the request were `3806450412cec62214819d05e8807c403bcb4ee0d74c4797aa2f2cc7c6bc18b2` and `0c73ebe2d276e377578cc11489a8eeb77ae3df5f36ae2b4130d9c14ea9eed11`; they differ from the earlier recorded values because the shared tree changed. The strict-ledger function was still present on inspection. Rust remains unverified.

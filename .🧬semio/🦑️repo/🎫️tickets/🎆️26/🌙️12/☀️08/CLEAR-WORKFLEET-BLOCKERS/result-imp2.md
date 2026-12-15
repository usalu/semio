# IMP2 result (lane IMP2, 14 Dec)

## Done
- Stage test (real hdiutil): no retry loop. `retryConcurrentChildChangeV1` is bounded (6 attempts, 250 ms steps); it only surfaced the expiry because it calls `checkResourceLeaseControl`. Per-step timing showed 17 sequential real hdiutil steps of 4-20 s each (create, stage write, import, commit, settle, release) adding up to 115-145 s on a host at load 50, against ONE test-wide loan of 160 s (bun timeout 170 s). Fix: the test-wide loan is sized as the sum of the steps (300 s, bun timeout 330 s) in the stage test; no product code touched.
- Typecheck residuals fixed: `nativeIdentityMismatchV1` implemented (cleanup/command: exported, `exact` now throws its diagnosable message with path, expected and found facts); receipt test `before` typing; journal `release.ts` cast; reservation darwin test `env` typed `NodeJS.ProcessEnv`; `recovered` test loosely typed corpus events.
- Two real defects found by the repo darwin test and fixed: (1) opening of the elastic `products` partition tried an ordinary re-quote and hit the "Products re-quote requires actual State release proof" refusal (store/reservation, `openRepositoryElasticChargeV1` now leaves Products to the released-State path); (2) reset schema `Partition` enum lacked `state` (schema fixed).
- Rust projection of `persistent-state-released` (journal 🦀️.rs: `Release` struct, `PersistentStateReleased` event, same closed predecessor rules, sequence cap 2^53-1) and Python oracle `🧪️tests/🐍️release.py` (SQLite, shares no code); Rust test over the shared `🔣️release.json` cases.

## Verified by
- Stage test: 1 pass (39 expects, 115 s) after the sizing change; also passed (142 s) with timing probes before it.
- Typecheck storage (273 files) 0 errors after fixes (last run only two reported files re-checked after the final edits: 0 errors); state (28 files) 0; repo opening/store 14 errors fixed, the two files re-checked 0.
- Tests: remount 4/0, journal release 2/0, identity 1/0, receipt 1/0, repo reservation darwin test 2/0 (the Products State-transfer re-quote and dedicated State partition), `cargo test -p semio-framework-native-storage-journal` 7/0 (incl. the new release test against the python oracle).

## Not done
- A final full storage+store typecheck after the last two test edits was not repeated (the two files alone are clean).
- `🤝️state-transfer` product file itself has no separate test file; its darwin coverage is the reservation test above.
- Rust twins elsewhere that mirror the reset `Partition` enum were not grepped.

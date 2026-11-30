# Presence live 2 (2026-11-29/30): hub build blocked, one product bug fixed

## Result
No live en/de run happened. No two-user pass or fail exists; nothing is claimed green. The os-hub binary was never produced, so the hub owner, users, relay, serve and journey were not started.

## What I tried
- `repo capacity run --memory=4096 --cpu=2 -- repo run os-hub:local-hub-owner -- http://127.0.0.1:8789 --packages stdio,gis,sourcing,space` (3 attempts, about 60 min): queued behind peers, then stuck in "Reading the project graph slice" with "graph service replaced, follow N of 64" churn (peers edit the tree every second) and one "service starting under launchd ... starb an SIGTERM" kill of the slice worker. Never reached the build. Stopped after more than 10 min without progress, as instructed.
- Native fallback via `presence-live-2-cargo.sh` (`cargo build -p semio-hub --bin os-hub -j 2` under a 4096 MB grant, shared `/Users/ueli/t/src-e2e`):
  - First build compiled 1444 crates and then FAILED on a product bug (below).
  - After the fix the second build queued about 25 min on the cargo artifact-directory lock held in turn by peers' long `cargo test` runs on the same target dir (sourcing editor tests, `semio-os-config-tests-2`, wasm builds) and never compiled a crate. I killed it (PID 591) to release its 4096 MB reservation.

## Product bug found and fixed
- Symptom: `semio-os-kernel-db-sync` does not compile: `no method named clone found for struct semio_framework_hash::Hasher` (`🪞️replica-sync-protocol/🦀️.rs` l.138, l.178 and `🎞️hello-replay-tail-and-execution/🦀️.rs` l.257 call `chain.clone().finalize()` to read a rolling chain hash without consuming it). This blocks every build of `os-hub` (and any hub-linked native target), so it would also have blocked the journey.
- Root cause: the in-house BLAKE3 `Hasher` (`🧰️framework/🔨️modules/🔏️hash/🦀️.rs`) and its `Blake3ChunkState` did not derive `Clone`.
- Fix: `#[derive(Clone)]` on both (`Hasher`, `Blake3ChunkState`) in `🧰️framework/🔨️modules/🔏️hash/🦀️.rs`.
- Test: `blake3_hasher_clone_finalizes_a_prefix_without_disturbing_the_original` appended to `🧰️framework/🔨️modules/🔏️hash/🧪️tests/🔬️unit/🦀️.rs` (clone finalised at prefix lengths 0, 1, 63, 64, 1023, 1024, 1025, 3000, 5000 equals third-party `blake3::hash` of the prefix; the original continues to the whole-input hash). NOT yet run: the cargo lock was never available. The os-hub dependency tree compiled up to this failing crate (1444 crates), so the fix only needs the crate and its dependants to compile.
- Wasm needed: no for this fix (the hub binary only; the sourcing component does not use `Hasher::clone`).

## Facts for the next run
- The sourcing hub component wasm in `.cache/b/p/m/browser/prototype/modules/🪵️sourcing/` was built 22:37 and contains the peer roster fix (peer `🦀️.rs` last edit 21:11).
- `local-hub-owner` is only reachable through the repo script door (`withBuiltLocalHubHostV1`/`startLocalHub` need a `ScriptInvocation`, resource leases, the bootstrap pipe handshake on fd 3 and the materialized trusted catalog bundle); replicating it natively with bun would re-implement that protocol, so I did not. The pieces that remain after a hub binary exists are exactly those in `presence-live.sh` (owner, users via `S_OS_HUB_BIN`, relay, serve, journey).
- When it runs: `S_OS_HUB_BIN=/Users/ueli/t/src-e2e/debug/os-hub sh presence-live.sh en de` needs the owner started through `repo run os-hub:local-hub-owner` (it builds its own binary through the repo store; the cargo binary is only for the `credential set` step).
- Blocker summary: the wave shares one cargo target dir whose artifact lock serialises everything; peers' hour-long `cargo test` runs on it starve other builds. A second target dir was not started (rule). Suggest the coordinator pauses other cargo users for one os-hub build (about 20 to 30 min cold, 1444 crates) or grants this agent the lock.

## Open items
- Build os-hub (`sh presence-live-2-cargo.sh <log> 4096 build -p semio-hub --bin os-hub`), run the hash test (`test -p semio-framework-hash blake3_hasher_clone`), then `presence-live.sh en de`.
- All hubSteps selectors remain unconfirmed.

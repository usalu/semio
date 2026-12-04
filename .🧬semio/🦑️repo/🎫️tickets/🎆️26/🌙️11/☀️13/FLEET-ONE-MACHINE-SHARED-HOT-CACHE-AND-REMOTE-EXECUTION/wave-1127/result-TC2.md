ready to land: TC1g (/Users/ueli/semio-wave-sp/1203/TC1b/stage), RM1e (/Users/ueli/semio-wave-sp/1203/RM1/stage); H447c unchanged (no Python fault); precheck OK for TC1g, RM1e, RT1b, A2e, LR1, H447c

# TC2 (12/04): the three gaps left by RS17

## 1. TC1f -> TC1g (typecheck and broker reds)
- **Broker red is live's, not TC1f's.** `🧯️available/🎫️broker` fails identically on live: the product added the `alone` rule (a unit, strict final link included, that fits the whole parent grant starts at once while nothing of the broker runs). The old test (parent grant 8 GiB, free memory 3 GiB over the margin, a 4 GiB link expected to wait) is stale. Fixed in the stage: two tests state the current contract (a link that fits the grant starts alone whatever the host spare is; a strict link waits for physical room while another unit runs and resumes when it fits). 22 pass. The stage's earlier `1 as const` edit stays.
- **Typecheck tests: 4 fails here, 2 on live.** Live's two are the scanner test (green now) and the DECLARATION DRIFT LAW (6 drifts on live). The stage fixed 2 of them and left 4: `sendHostFrameV1`, `sliceQuietSinceV1` (host `.d.mts`), `requirePinnedImplementationFactsV1` (observation `.d.mts`), `renderEditRestartV1` arity 3 != 4 (format-stamps `.d.mts`). All four declared in the stage (two new files with live bases). The drift law now passes. The other two fails (GENERATED INPUTS 60 s, settlement 5 s) are load timeouts: GENERATED INPUTS takes 67 s on live too at load 47 (passed earlier at lower load), settlement passed on rerun.
- Overlay artefact found: the overlay builder copies the stage tree without a 3-way merge, so `slice-pool/🟨️.d.mts` lost live's new `listProcesses` and produced false errors in 3 importer tests. Proof must merge stale-base files (`git merge-file`), as the land does.
- Typecheck with importers (352 files, 319 importers), overlay's own typecheck policy (ambient matchers applied): 0 errors in touched files; 6 errors remain in 4 untouched importer tests (worker-memory x3, slice-orphan, exhaustive-hold, snapshot read), unrelated to the stage (live declarations/typing).
- Re-chain: A2e's broker-test base was the old TC1f tree; re-based onto the new TC1g tree (clean 3-way). `after` TC1f renamed to TC1g in LR1 and A2e. TC1g is not in flight.

## 2. RM1d -> RM1e (never compiled)
- Crates: semio-framework-repo-mcp, -mcp-repository, -mcp-build-surface, -mcp-build-runner, -mcp-stdio, -cli-mcp-verb, -cli-verbs, -cli (all dependents of the split).
- `repo cargo` in an overlay waited on the scheduler writer queue (holder: the land train's batch bun, 14+ min, position 1) and starts overlay-local collectors, so it was stopped by pid. Used the pinned nightly-2026-07-20 cargo directly with `--config` overrides (no rustc wrapper, private `build-dir`), private `CARGO_TARGET_DIR`, nice 15, offline, 2 jobs.
- `cargo check --lib` of the 8 crates: clean, 6 min 33 s. `--tests` of the six mcp crates: **2 real errors** in `mcp/🧪️tests/🔬️unit/🦀️.rs` (`RpcError`, `CODE_SERVER_BUSY` came from the old `use super::*`), 1 unused import in `⏳️tasks`. Fixed in the stage; `--tests` and `--all-targets` of cli and cli-verbs: 0 errors. Not covered: the launcher's per-crate source-boundary gate (bytes unchanged by 2 import edits).
- Re-chain: RT1b's unit-test base moved onto the RM1e tree; RT1b's own import line hand-merged (adds `RpcError`, `CODE_SERVER_BUSY`). `after` RM1d renamed to RM1e in A1R and RT1b. RM1e is not in flight.

## 3. Python 3.11 (H447c): no repo fault
- The repo pins CPython 3.14 for tests (registry tool `python`, `locate: managed-python`, provision `repo tools setup toolchains python`). The land gate runs `repo test-file`, which binds `SEMIO_TEST_PYTHON_BINARY` to that pinned interpreter through `pinnedTestToolsV1`; PATH is never consulted (`requirePinnedTestToolV1`).
- It is provisioned on this host: `.cache/b/t/m/python/interpreters/cpython-3.14.4-macos-aarch64-none/bin/python3`. With it the cargo-grant test is 17 pass, 0 fail (it was 15 pass, 2 fail with `which python3` = 3.9). The 3.9 failures came from the proof scripts binding `$(which python3)`, nothing else. Gates and workers are unaffected; no oracle change, no H447d.
- For later lanes: bind `SEMIO_TEST_PYTHON_BINARY` to the pinned interpreter path above, never `which python3`.

## Cleanup
Overlay `~/.l/3f08/boot-TC2`, the private target dir and `/Users/ueli/semio-wave-sp/1204/TC2` deleted. No git writes, no pkill.

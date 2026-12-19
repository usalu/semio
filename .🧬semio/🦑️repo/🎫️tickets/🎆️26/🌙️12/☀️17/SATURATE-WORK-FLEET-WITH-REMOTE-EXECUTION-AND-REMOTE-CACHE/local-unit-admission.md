# Local units wait for memory, they never fail the build (2026-12-18, g1-server)

A = `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/`, U = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/`, H = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🪝️hooks/`.

## 1. Root cause (evidence: `🗑️generated/lock/draw-wasip2.txt`, `🗑️generated/local-unit/rust-test.log`)

A unit that compiles locally and needs more than the 30 MB left in the cargo grant (618 MB `semio_framework_pack_json_source_sink`, `--target wasm32-wasip2`) correctly asks the host ledger to grow the grant ("asking the host to grow the grant by 588 MB"), queues in the fair queue and prints a progress line every 30 s. With several concurrent `repo cargo` runs the host has 12288 MB reserved, so the growth waits. The wait is correct and cancellable, but it is cut at 120 s (`Policy.bounds.tempfailMilliseconds`: the wrapper must end so that Cargo frees its unit locks): "waiting for grant growth was cancelled after 120 s", `[admission-tempfail] ... NOT RUN (capacity, retry later)`. That exit is by design not a verdict; the layers above rerun the whole build. The defect was in those layers: all three reran only under a budget and gave up with the last tempfail as the build's failure:

| Layer | Old end of the reruns |
|---|---|
| `repo cargo` native (`H🦀️.rs` `drive`) | `queueMilliseconds` (45 min) since the last round that started more units |
| TS native artifact builds (`A🔁️tempfail/🟦️.ts` `retryArtifactCompilerTempfailV1`, used by the component pass, plugin driver stages, wasm provider, prepared renderer, native fallback) | `tempfailStalledRuns` (3) consecutive runs that finished no unit, i.e. about 6 minutes of a busy host |
| TS Cargo step (`retryWhenTempfailV1`, `U🔁️refused-unit`) | `queueMilliseconds` of wall time from the first run |

So a unit that fits the host but waits for memory other agents hold ended the whole build as `admission-tempfail`.

## 2. Fix (schema first, one rule in three implementations)

Rule (schema `A🧬️schema/🔣️.json`, `Policy.bounds` description): a run that ended only on units that waited for admission or memory is run again without any limit of count or time; the pause doubles from 5 s to 30 s and stays there; every run prints a bilingual line (`no time limit, finished units are kept, cancel to stop`); cancellation ends the pause (130); success, a failure of another kind and the final refusals (`[parent-memory-final]`, `beyond-host`, `no-host-fits`: a unit that can never fit) end it. `tempfailStalledRuns` is removed from the schema; `queueMilliseconds` now only bounds one unit's wait in the broker queue.

- TS: `retryArtifactCompilerTempfailV1` and `retryWhenTempfailV1` lose the stalled count and the clock budget (`now` port removed); `retryCargoBuildOnTempfailV1` follows.
- Rust: `drive` loses `began`, `retry_budget_start`, `tempfail_again`, the started-unit counting (`unit_start`, `Round.started`) and the shared vector `session/🧪️tests/retry-budget.json`; the `tempfailRetry` text (`🛤️native/🧬️schema/🔣️.json`, en and de) says "no time limit ... cancel to stop".
- First offload then queue: unchanged and already correct inside each run (`settleRefusedUnitV1`: offload to the fleet each round, then queue again); the rerun starts every unit again at the offload gate, and a unit above `beyond-host` ends finally (never waits).
- Not changed: the 120 s wrapper bound (it exists to free unit locks of other Cargo processes), the broker's growth wait (900 s), the unit-cache slot wait.

## 3. Tests (vectors + independent oracle)

- `A🧪️tests/⌛️deadlines/tempfail.json` (shared by TS and Rust): pause rows for rounds 1000 and 100000 stay at 30000 ms (the unbounded runs keep a bounded pause); `onlyTempfail` rows unchanged (final refusals are not tempfail).
- `A🧪️tests/🔁️tempfail/🟦️.ts` (10 pass): 500 stalled runs then success with a bilingual report each, pause capped; progress resets the pause (`[5,5,10,5,5,10,20] s` oracle); the schema has no `tempfailStalledRuns`; 40 reruns of a component pass tempfail succeed.
- `A🧪️tests/🥇️keep-place` (6 pass) lost its budget rows and the budget half of the Python oracle `🐍️.py` (order oracle stays independent).
- `U🧪️tests/🔁️refused-unit/🟦️.ts` (16 pass): 1000 waiting runs then success replaces "the spent budget ends it".
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/🧪️tests/💽️recovery/🟦️.ts` (14 pass) and the prepared renderer `admission-retry.test.ts` (2 pass; the `stalled` row is gone).
- Rust: `repo cargo ... -- test -p semio-framework-repo-cli --lib -- hooks::` 7 pass, among them `a_run_that_failed_only_on_waiting_units_is_run_again_without_a_limit` (reads `tempfail.json`, asserts no run-count bound in the schema and the pause cap after `u32::MAX` rounds). Log `🗑️generated/local-unit/rust-test.log`; that very run showed the mechanism live: 4 units tempfailed at 125 s, the old binary reran (run 1) and the build finished.
- Pre-existing, untouched: `🕸️wasm-build/🧪️tests/tempfail-retry.test.ts` and `admission.test.ts` import `retryWasmCargoOnTempfailV1`, which has no implementation in the tree (half-landed); their budget assertions are stale and need the implementation first.

## 4. Promotion and install

`SEMIO_REPO_SEAL=promote repo doctor --only=tools --language=en`: first attempts lost the promotion lock to another promotion (exit 1, no pointer moved), the third (`promote-loop.sh`, retry with 20 s pause) promoted. `repo run repo-mcp:install` published generation `2c8e8a29f157` (source snapshot `30bfc9c53757`, which holds these edits) and the installed `repo` dispatches to it; the post-install graph service start reported `repo:install failed (1)` (known, the first repo call starts it).

## 5. Verification

Installed binary `2c8e8a29f157`, two concurrent cold runs, fresh `--target-dir` in `🗑️generated/local-unit/{ta,tb}`, unique `--cfg=semio_cold_*`, `repo cargo --store=shared --configuration=prototype -- check`, started 20 s apart (logs `run-a.log`, `run-b.log`):

| Run | Crates | Result |
|---|---|---|
| A | `semio-framework-capacity-run-admission` + `-request` (about 150 units) | exit 0; the first pass had 8 `admission-tempfail` lines (growth waits cut at 120 s while run B held the ledger), the loop printed "running the build again in 5 s (run 1), no time limit ... cancel to stop", the second pass was admitted (`3982 of 8192 MB`, reduced start 1920) and finished |
| B | `semio-framework-repo-fleet-status` + `-typecheck-planner` | exit 0 in 4 m 42 s |

Before the fix the same shape ended the build after the first stalled rounds (45 min / 3 runs without progress). Not demonstrated: a host that stays full for hours (the loop is then endless by design, one line per run, cancel with Ctrl-C / `scheduler_cancel`).

## 6. Open points

- The growth ask loses its place in the host fair queue when the 120 s bound cuts it (`firstAskedMs` keeps the place only in the broker queue); a cross-run ticket for the ledger growth request would shorten the wait under heavy contention.
- `retryWasmCargoOnTempfailV1` has no implementation (stale tests, see section 3).

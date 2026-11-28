# First-open speed floor

A real shipped plugin's cold first open is measured as guest fuel (interpreter instructions) per second and judged against a floor that is declared in JSON, so an unoptimised interpreter can no longer pass for a broken feature (background: ticket 26/11/26 SEMIO-MCP-WORKING-END-TO-END, proposal 13).

## What is measured

- Scenario `dag-editor-first-open` (`🏎️bench/🔓️open/🎯️scenarios/🔣️.json`): the shipped hub composition `dag` (`🌎️hub/🧩️compositions/🕸️dag/🧩️component`, app `s.dag.dag@1/*#editor`), built as a wasm32-wasip2 component and opened with `Event::InstanceOpen` on the in-repo owned interpreter (`OwnedRuntime`), with the same per-turn fuel quantum (20 M) and generous retained grants that the MCP host needs.
- Bounded: the probe stops at 300 M fuel cap or when the open settles, whichever comes first; progress is printed after every turn (`FIRST-OPEN-PROGRESS`) and forwarded as `bench:` progress; cancelling `repo bench run` terminates the whole process tree.
- The Rust probe is `first_open_speed_probe_of_a_real_plugin` in `🖥️host/🧪️tests/🔬️owned-instance-open/🦀️.rs` (an `#[ignore]` test of the package `semio-plugin-host-guest-laws`, started only by the bench). It prints one `FIRST-OPEN {fuel, wallMs, turns, settled}` line. The bench computes `fuelPerSecond = fuel / wall seconds of the turns` itself (the printed rate is ignored). Compile, component build and instantiate time are excluded; the rate is interpreter throughput only. An open that spends under 20 M fuel is refused as meaningless.
- Metrics of the new probe kind `open`: `fuelPerSecond` (new unit `rate`), `fuelSpent`, `wallMs`.

## The floor and why that number

Declared in `🏎️bench/🎯️slo/🔣️.json` (validated by `🏎️bench/🧬️schema/🔣️.json` by `repo bench`, `benchSloIssuesV1`), objective `first-open-dag-editor-fuel-rate-min`: `metric fuelPerSecond`, `statistic min`, `direction higher`, `gate 8 000 000` (the floor), `goal 20 000 000`, `enforcement blocking`, `source speed-floor`. No number of it exists in code (a test asserts that).

Reasoning: the note ticket measured the cold open at about 4 M fuel/s with the interpreter crates at opt-level 0 and about 13 M at opt-level 3 (about 31 M after the per-quantum bookkeeping change). 8 M lies between (2x above debug, 1.6x below the first optimised rate, 4x below the current one), so a build that loses the opt-level override or a regression that halves throughput fails; `warn` between 8 M and 20 M, `pass` from 20 M.

## Measured value on this machine

NOT MEASURED. `repo bench run --slo=first-open-dag-editor-fuel-rate-min` ran through the whole bench machinery (list, select, progress, nested `repo cargo test`), but the host load was about 140 on 10 cores and the cold build of `semio-plugin-host-guest-laws` plus the dag wasm component had not finished after more than 30 minutes, so no `FIRST-OPEN` line was produced. The Rust probe is therefore uncompiled and unrun; its field names (`TurnResult.fuel_used`, `Budget::original`, `runtime.instantiate/execute_turn`) were copied from the neighbouring tests, not checked by a compiler. The floor of 8 M fuel/s is derived from the note ticket's numbers for the note actor, not from a dag measurement.

## How to run

```
repo bench list                                              # shows first-open-dag-editor-fuel-rate-min
repo bench run --slo=first-open-dag-editor-fuel-rate-min --file=first-open-report.json
repo test-file 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📏️incremental/🏎️bench/🔓️open/🧪️tests/🟦️.ts
```

The run needs the live checkout (it builds with `repo cargo --store=shared --configuration=prototype`), not the disposable copy. A probe that cannot be measured fails the run (it is never `unproven`/green), because a blocking floor that silently passes is worthless. `--file` takes a declared report name (the report lands in the diagnostics store), not a path.

## Tests (language-agnostic)

`🏎️bench/🔓️open/🧪️tests/🟦️.ts`, fixture `🧫️fixtures/🔣️.json`, independent model `🐍️oracle/🐍️.py` (standard library only): verdicts around the floor (4 M fail, 7 999 999 fail, 8 M warn, 13 M warn, 20 M and 31 M pass), the rate computation and output parsing equal the Python model; the scenario document, line and outcome follow one JSON schema (checked with Ajv); the objective is blocking/higher/neutral; a build at opt-level 0 fails and at opt-level 3 passes the declared floor; the CI job exists. 8 tests pass; the pre-existing bench suite (49 tests) still passes; `repo typecheck` of the touched files passes.

## CI wiring

`.github/workflows/build-system.yml`: new job `first-open-floor` (linux, after `smoke`, blocking, no `continue-on-error`) runs `repo bench run --slo=first-open-dag-editor-fuel-rate-min` and uploads the markdown report; documented in the header comment. The existing non-blocking `bench` job (`--slo=all`) now also records the objective. The ci workflow laws (`🧾️ci-report/…/🔀️workflow`, `🎛️dashboard/…/🏗️ci`) pass with the new job.

## Files

- Bench core: `🏎️bench/🟦️.ts` (kind `open`, metrics, unit `rate`, formatting, neutral/scenario rules), `🏎️bench/🧬️schema/🔣️.json`, `🏎️bench/🏃️runner/🟦️.ts` (open branch, `open` port, real port), `🏎️bench/⌨️command/🟦️.ts` (no disposable copy for open), `🏎️bench/🧪️tests/🟦️.ts` (neutral count), `🏎️bench/🎯️slo/🔣️.json`.
- New lane `🏎️bench/🔓️open/`: `🟦️.ts`, `🏃️runner/🟦️.ts`, `🧬️schema/🔣️.json`, `🎯️scenarios/🔣️.json`, `🧪️tests/{🟦️.ts,🐍️oracle/🐍️.py,🧫️fixtures/🔣️.json}`.
- Rust probe: `🖥️host/🧪️tests/🔬️owned-instance-open/🦀️.rs`.
- CI: `.github/workflows/build-system.yml`.

## Unverified / notes

- The Rust probe never compiled, the floor was never exercised against a real open, and the CI job was not run (also: `repo tools setup all` must provide the wasm32-wasip2 target on the CI runner; assumed from the existing component build).
- Whether `dag` opens with empty config and settles or only exhausts the 300 M cap is unknown; both produce a valid rate. If the first real run shows a different dag rate than 4 M (opt 0) / 13 M (opt 3), adjust `gate` and `goal` in the objective table only.
- A failed probe throws (fails the run) instead of the usual `unproven`; no unit test covers that branch.
- The existing `bench` CI job passes `--file="$BENCH_REPORT"` (a path), which `repo bench` refuses (report names only); the new job avoids it. Not changed.
- `dag` is the smallest shipped plugin chosen, not `note` (the note cold open needs about 5.4 G instructions); the floor is a rate, so it does not depend on which plugin is opened, but the rate of dag was not compared with note's.

## Coordinator follow-up (2026-11-28 04:20)

- I re-ran the bench tests myself: `🔓️open` passed 8/8 and the bench core passed 49/49.
- I tried to compile the probe with `repo cargo --store=shared --configuration=prototype -- check --tests -p semio-plugin-host-guest-laws`. After 66 minutes at load 119 it failed upstream in `semio-framework-job`: a peer's half-landed edit, `unresolved import spawn_ack::SPAWN_RETRY_PULLS`. That is not this change, but it means the probe crate was never reached, so the probe is still not compiled.
- I checked the probe statically instead. It uses the same `Budget::original`, `execute_turn`, `instance_open_event` and `test_native_authority` calls as the tests above it in the same file, and its dev-dependencies (`semio-framework-value`, `semio-framework-test-fixtures`, `serde_json`) are declared in the guest-laws `Cargo.toml`.
- Next step: once `semio-framework-job` compiles again, re-run that check, then run `repo bench run --slo=first-open-dag-editor-fuel-rate-min` on an idle host and recalibrate `gate`/`goal` from the measured dag rate.
- These bench and CI files were edited live by the sub-agent, not through `repo land`.

## Worker feedback wave 5 (2026-11-28 19:40–20:55)

Feedback: "speed limits as tests, readable profiles, fail fast".

### First real measurement attempt, on fleet workers through the test-file remote port

- Proof file: `🧰️scripts/RCF/proof/first-open.test.ts` in the fleet ticket, now deleted. Driver: `🧰️scripts/RCF/offload.ts`.
- g1-m01: the run was refused with `Undeclared original Repo build selection`. My proof passed the test-file's `SEMIO_*` variables to the nested `repo cargo`. The bench strips them (`incrementalChildEnvironmentV1`), so the bench path itself is fine.
- g1-m15, with the environment fixed: the build reached source admission (unit 478 of 534), then `repo cargo` refused: **`semio-plugin-interpreter` exceeds its source boundary, 263281 of 262144 bytes, 21 of 32 files**. A peer grew the crate today (`🏗️instance/▶️invocation`, 15:58).
- Every native host build is therefore refused. The probe has still never compiled, and the floor has still never been measured. `SPAWN_RETRY_PULLS` is gone, so the earlier upstream break is fixed.

### Staged: `handover-open-steps.md` in the fleet ticket's wave-1127 folder

- Per-step time limits:
  - the build, compile, instantiate and answer limits are declared per scenario;
  - "processing one answer" is the codec genesis of `s.dag.dag`;
  - the turn limit is derived from the floor's gate.
- The Rust probe fails at the end of any step that overran its limit.
- The TS runner stops the probe the moment the running step overruns, on an injected clock.
- The Python oracle, the fixture and Ajv cover limits, overruns and progress lines.
- Proven on worker g1-m15: 11/11. The Rust part is only read; the train's Rust check is its first compile, and it is blocked by the crate boundary above.

### Function names in prototype builds: not changed, no evidence yet

- `wasm-opt --strip-debug --strip-producers` runs only when the build mode is `release` (`🌐️browser-bundle/🏗️materialization/🪶️wasm-opt`).
- The cargo profile policy (`🎚️mode/🦀️profile`) has no `strip` setting.
- No vite or esbuild `minify` option is set anywhere, so production `vite build` minifies by default.
- No built prototype core module exists on this Mac to inspect for a `name` section. Inspect one first (custom sections of the `*.core*.wasm` that jco or native-transpile writes in prototype mode), then fix the layer that drops the names.

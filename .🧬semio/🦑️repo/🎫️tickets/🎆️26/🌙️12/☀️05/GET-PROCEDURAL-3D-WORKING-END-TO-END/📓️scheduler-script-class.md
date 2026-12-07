# Scheduler: script class and closure-scaled cargo reservations

## Root cause

- `runScheduledInvocationV1` (`🏗️build/🧭️invocation/🗓️schedule/🟦️.ts`) built every job with `class: scheduledInvocationClassV1(args)` (always `compile` except interactive capacity services) and `estimateClass: "phase:compile"`. The reservation (`reserveMegabytes`, 9651) is the learned `phase:compile` peak x 1.25, so every job of every kind shared one learned, workspace-maximum number.
- `repo run <project>:<target>` (`🧭️invocation/🏃️run/🟦️.ts`) never looked at what the planned tasks execute. Every target is `executor: repo:script` with `options.command` (`repo ./📜️script.ts <sub>`), so the executor name carries no signal; the command line does.
- `repo cargo ...` (`🌡️host-capacity/🟦️.ts`, `schedule()`) passed an estimate only for the light cargo inspection path; a normal `check -p one-crate` fell through to `phase:compile`.
- The Rust side (`⌨️command/🏃️run/schedule.rs`) only schedules `capacity run` with explicit or `phase:compile` memory; it never classifies `repo run` or `repo cargo`, and the Rust tick/store pass `class` through without switching on it (only `plan` and `service` are special). No Rust twin of the classifier exists, so none was added.

## Change

- New `🧭️invocation/🗓️schedule/🏷️work-class/🟦️.ts` with schema `🧬️schema/🔣️.json` (policy constants and vector schemas):
  - `workKindOfTasksV1(graph, tasks)`: a planned closure is `script` only when every task, dependencies included, is a no-op or a command whose every chained segment is `repo <x>script.(ts|mjs|js) <subcommand>` with the subcommand authored as compiler-free (`journeys`, `journeys-*`) and no word that is a compiler program (`cargo`, `rustc`, `tsc`, ...). Unknown tasks, unreadable graphs, other subcommands: `compile` (conservative).
  - `scriptScheduledEstimateV1`: class `phase:script`, floor 2048 MB, learned from scripts only (so browser journeys book roughly 2 GB, not 9651).
  - `cargoEstimateClassV1` / `cargoScheduledEstimateV1`: buckets by package closure size (1, 4, 16, 64 -> `phase:cargo:le<N>`). A bucket books its own measured peak x 1.25; until it has measured data it books the flat `phase:compile` reservation (never an unmeasured guess, so no new hard-limit kills) and teaches its own class. Whole-workspace or unresolved selections stay flat.
- `🗓️schedule/🟦️.ts`: `cargoReachV1` extracted from `cargoFingerprintV1` (shared closure), `cargoClosureSizeV1`, `scheduledCargoEstimateV1`, new `class` option on `runScheduledInvocationV1`.
- `🏃️run/🟦️.ts`: `plannedWorkV1` classifies the plan from the handoff slice graph and passes `class:"script"` plus the script estimate for every scheduled attempt.
- `🌡️host-capacity/🟦️.ts`: the non-inspection cargo path now passes the closure-scaled estimate.
- Schemas: `JobClass` and the finished-job class enum gain `script`; the learned-estimate schema's estimate class is a pattern covering `phase:script` and `phase:cargo:le<N>`.

## Tests

`🧭️invocation/🗓️schedule/🧪️tests/🏷️work-class/`: neutral `🔣️.json` vectors (16 class cases, 9 bucket cases, 10 cargo closure cases), independent Python oracle `🐍️.py` (shlex plus breadth-first walk) compared with the TypeScript results, schema validation with Ajv, and a learning test with a real file store (script floor, flat fallback, bucket teaches and then reserves less).

Limits: script-only subcommands are an authored allowlist (`scriptOnlySubcommands`); other `repo ./script.ts <sub>` targets stay compile until listed. Jobs already queued keep their stored 9651 reservation; they are not touched.

## Regression check

- `repo typecheck` over the five edited sources and the new test: not completed. `--local` waited 166 s for 4096 MB (host short by 5550 MB) and was cancelled; the fleet attempt ended with "type check was cancelled" after the 25 min limit. No type errors were reported; this is not a pass.
- `repo test-file` in one batch over 89 files (`🧭️invocation/🗓️schedule/🧪️tests/`, `🗓️scheduler/🧪️tests/`, `🌡️host-capacity/`; `🧭️invocation/🏃️run/` has no tests): 82 files passed, 7 tests in 6 files failed. Rerun of those 6 files after the fix below: 2 passed outright, 4 still fail.
- Fixed, root cause in the test: `🌡️host-capacity/🧪️tests/🔁️restart/🔄️graph-yield.test.ts` expected the live inherited grant directory to hold only `<id>.json`. The gate (TS and `🎫️gate/🦀️.rs`, `format_suffix`) writes an `<id>.format` sidecar beside every grant and removes both on release (the later `[]` assertion proves it), so the test now expects both entries. No source change, so TS and Rust stay as they are. Rerun: passed (6 pass, 0 fail).
- Still failing, not caused by my edits:
  - `🌡️host-capacity/🧪️tests/🦀️cargo-scaling/🟦️.ts` (2 fleet-eligibility timeouts): these tests pass `ports.directory` without a store, which returns before the scheduled cargo path my change touches.
  - `🌡️host-capacity/🧹️disk-recovery/🖼️image-slack/🧪️tests/♻️reclaim/🟦️.ts` (2) and `🧹️disk-recovery/🧪️tests/🗑️staging/🟦️.ts` (1): disk recovery, no shared code with the scheduler change.
  - `🧭️invocation/🗓️schedule/🧪️tests/🎟️explicit-memory/🟦️.test.ts` (unit floor case): another agent's test and `capacity run` command edit expect unit-sized floors from `scheduledInvocationEstimateV1`, which does not implement them yet; my diff against HEAD does not touch that function.

## Light cargo subcommands

- Policy (`🏷️work-class/🧬️schema/🔣️.json`): `cargoLightSubcommands` (`metadata`, `tree`, `locate-project`, `generate-lockfile`, `update`, `fmt`, `pkgid`, `verify-project`, `read-manifest`, `search`, `version`, `help`), `cargoLightClass` `phase:cargo-meta`, `cargoLightFloorMegabytes` 512.
- `cargoSubcommandV1` takes the first argument after `--` that is not a flag or `+toolchain`; `cargoCommandIsLightV1` checks it against the policy; `cargoLightScheduledEstimateV1` books the learned `phase:cargo-meta` class with a 512 MB floor.
- `scheduledCargoWorkV1` (replaces `scheduledCargoEstimateV1` in `🗓️schedule/🟦️.ts`) returns job class `script` plus that estimate for a light subcommand, so it takes neither the compile class nor the 9651 MB reservation; other commands keep the closure-scaled estimate. `🌡️host-capacity/🟦️.ts` passes both class and estimate.
- Vectors: 12 subcommand cases in `🧪️tests/🏷️work-class/🔣️.json` (flags before the subcommand, `+nightly`, compiling subcommands, `test metadata`, no `--`), checked by the Python oracle too.
- Result: `repo test-file` on work-class and explicit-memory in one batch: work-class 6 pass, 0 fail; explicit-memory 2 pass, 0 fail (the earlier unit-floor failure is gone, fixed by the other agent).
- Limit: a flag that takes a value before the subcommand (`--manifest-path x metadata`) reads `x` as the subcommand and stays compile (safe side). If `repo cargo` resolves `metadata` on an earlier light path (`lightCargoResolutionV1`) it never reaches the scheduler at all; the already queued jobs keep their stored 9651 MB.

## Light cargo skips the host-capacity FIFO

- Root cause of the 300 s wait: not the scheduler but the decision engine of the capacity gate (`🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts`): a request that is not the head of the line waits `queue-order` behind an older request that does not fit, and behind the compile barrier.
- Change: `HostRequestV1.light` (schema `🧬️schema/🔣️.json`). A light request is exempt from the head-of-line rule and goes ahead of the barrier exactly like an interactive service, but without the service's extra unmanaged slack, so it still has to fit its own small reservation in free memory and budget. TS: `light` beside `service` in `📏️decision/🟦️.ts`; Rust twin: `light()` beside `service()` in `📏️decision/🎫️queue/🦀️.rs` (same two places).
- Admission (`🌡️host-capacity/🟦️.ts` in the library): a cargo command whose subcommand is in the policy light list sets `light`, books the fixed script reservation (`policy.kinds.script.megabytes`, 1 job, no per-job memory) and no longer scales as a compile. The memory is a fixed small constant, not a learned estimate.
- Scheduler class end to end: new test in `🏷️work-class/🟦️.test.ts` runs `runScheduledInvocationV1` against a real file store for `cargo --store=shared --configuration=prototype -- metadata --format-version 1 --offline --manifest-path 🌎️hub/Cargo.toml` and reads the running job: class `script`, reserve 512 MB; `check -p ...` runs as class `compile`. First run: class assertions passed, one over-strict assertion on the compile amount failed (fresh store books the flat floor), fixed; rerun not completed (see below).
- Ordering vectors: `🌡️host-capacity/🧪️tests/🪶️light-first/` (fixtures, Python oracle, test): 2 pass, 0 fail. Two native scenarios added to `📏️decision/🧪️tests/native-cases.json` for TS/Rust parity.
- Tests run (one batch): light-first, decision (SQL oracle), service-first, light-cargo, cargo-scheduler, explicit-memory all passed; work-class 6 pass, 1 fail (the over-strict assertion above, since corrected).
- NOT verified: (1) rerun of the corrected work-class test: `repo test-file` could not get capacity and timed out (swap 4.5 of 5 GB); (2) Rust: the `cargo test -p semio-framework-capacity-decision -p semio-framework-host-capacity-tests` call stayed at scheduler queue position 5 to 10 for 85 minutes behind other agents' compile jobs and was stopped by me; so the native-evaluator parity run of the two new scenarios did not happen. The Rust change is the same two-line edit as the TS one but untested. Run with the evaluator built: `SEMIO_NATIVE_CAPACITY_EVALUATOR=<host-capacity-evaluator> repo test-file 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🧪️tests/🟦️.ts`.

## Why `repo journeys` still booked 9651 MB compile, and the declared work class

- Measured on the live plan slice (`plans-*/<hash>.json` in `$TMPDIR/semio-repo/501/`): the `journeys` target of `@semio-tech/framework-os-dev` is `command: "repo ./📜️script.ts journeys"`, cache false, and the graph inference adds a `dependsOn` of 10 Rust tasks (`framework-editor-rs:wasm`, `framework-actor-rs:typegen`, `framework-rs:generate`, `ui-rs:generate`, ...), inferred from the script's source closure. The old classifier looked at the whole closure (`scoped.tasks`), so those compile tasks made it compile, whether or not they were up to date. The command string itself matched; the cause was the closure, not the matcher or a failed graph read.
- Fix 1, what actually executes: `executingTasksV1` (`🧭️invocation/🏃️run/🟦️.ts`) takes the requested targets plus the stale tasks of the plan; tasks that are up to date start no process and no longer count. A stale compile dependency still makes the run a compile (it really compiles).
- Fix 2, an explicit declaration instead of a subcommand allowlist: `metadata.semio.work = {"version":1,"class":"script"}` on the target, schema `🏗️build/🏃️execution/🧬️schema/⚖️work.json` (closed: only version 1, class script), wired like the neighbouring `💾️cache.json`: `TARGET_WORK_SCHEMA` in the coordinates, `targetWorkClassV1` in `🎯️target-policy/🟨️.mjs` (declared in `🟨️.d.mts`), called by the project assembly for every target, so a refused declaration fails graph inference. `scriptOnlySubcommands` is gone from the work-class policy; an undeclared target is a compile. A declared script is still a compile if any of its command segments names a compiler program.
- Declared: `journeys` (`🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📋️project.json`) and `journeys-generation3d` (`✏️s/🧑‍💻dev/📋️project.json`), the only two `script.ts journeys` targets.
- Tests (`repo test-file`, one batch with explicit-memory): work-class 9 pass, 0 fail; explicit-memory 2 pass, 0 fail. New: 16 class vectors with declarations (and the Python oracle), a test that builds the graph target from the real `project.json` target through `neutralBuildTargetV1`, runs `plannedWorkV1` for an up-to-date and a stale-compile-dependency plan (script / compile) and, with a real file store, reads the running job: class `script`, reserve 2048 MB; a schema test over the declaration and over every declaration in both project files.
- Not verified: the graph inference path (`targetWorkClassV1` wiring in the assembly) is not exercised by a test, and a running `repo`/service must regenerate the graph (the declaration lives in the project files) and load this code before `repo scheduler status` can show `script`; the live tool pins its own code per run. If `plan.stale` omits uncached dependencies that always run, those would be missed; I did not confirm how `stale` treats `cache:false` tasks.

## Bounded light backfill in the scheduler tick

Live evidence: a `script` job at 512 MB still waited behind queued 9651 MB compiles while one compile ran. Cause: the existing backfill never applied to a `top` head, and after twice the aging bound its rule counted the running top compile that started after the head was submitted (9651 + 512 + 9651 > 14336).

Change (TS `🗓️scheduler/🟦️.ts` `decideTickV1`, Rust `🗓️scheduler/⏱️tick/🦀️.rs`, oracle `🗓️scheduler/🧪️tests/🐍️.py`, schema `🗓️scheduler/🧬️schema/🔣️.json`):

- New policy keys: `backfillMaxMegabytes` 1024, `backfillMaxRunning` 4, `backfillClasses` plan/script/test/generate.
- When the head does not fit and no older branch chose a job, a queued job is chosen if it is light (class in `backfillClasses`, or reservation at most `backfillMaxMegabytes`), it fits the budget and the host now, fewer than `backfillMaxRunning` light jobs run, and `reserved by running light jobs + job + head <= budget`. The last term is the EASY bound: the head always fits beside the running light jobs, so it starts the moment the non-light jobs that block it end. It also applies to `top` heads. Compiles above the size bound are never backfilled.
- The estimate-class pattern in `📈️learn` now admits `phase:cargo-meta`.
- Vectors: `light-backfill-beside-blocked-top-head`, `light-backfill-never-delays-head`; the two corpus scenarios where a 500 MB compile overtook a blocked head were re-recorded from the oracle (`backfill-and-drain`, `top-waits-for-memory-only-light-overtakes`, renamed). Two unit tests that asserted strict reservation against a small compile now pass `backfillMaxMegabytes:0` for the strict case.
- Results: `repo test-file 🗓️scheduler/🧪️tests/🟦️.ts` 41 pass, 0 fail (oracle corpus plus 80 seeded random scenarios). The other 19 scheduler test files: 18 pass; `🛫️single-flight/🟦️.ts` fails on "A test reached the live repository store ... privateRepositoryWorkspaceV1" (cache-budget path fence, unrelated to the tick).

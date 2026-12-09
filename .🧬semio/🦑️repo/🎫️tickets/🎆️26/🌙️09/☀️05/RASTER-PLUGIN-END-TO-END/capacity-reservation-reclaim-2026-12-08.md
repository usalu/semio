# Capacity Reservation Reclaim and Warden Kill Diagnosis, 2026-12-08

Continues `capacity-head-of-line-2026-12-08.md` (open items a and c, and the unverified Rust change).

## Root cause

1. **Over-reservation (a).** A grant that does not retain its reservation is charged its whole reservation while it ramps (`rampMilliseconds`, learned per class, 1106 s for cargo). Inside that window only two rules could release the unused rest: the idle rule (holds under 25 percent of the reservation, `rampIdleObservedBasisPoints`) and the settled rule (15 minutes, `settledAfterMilliseconds`). A run-many of 4 jobs booked 4679 MB and holding 1246 MB sits at 26.6 percent: neither idle nor settled for 15 minutes, so all 4679 MB were charged and new work waited on an idle host. The measured-curve elastic charge (`elasticHostMegabytesV1`: peak, observations, steepest recent rise) existed only for grants that retain their reservation; the ramping branch never consulted it.
2. **Live evidence is partly the sealed snapshot.** The live gate (`repo leases status`) still shows `cargo 4027 MB reserved, 693 MB used` (17 percent): that case is already covered by the pending idle/keep-floor change of the first report and is not live until promotion.
3. **Kill diagnosis (c).** `HostWardenCancelledErrorV1` and the cancel records were consumed only by the native-build retry paths. A plain `repo cargo` / `repo run` that ends because the warden killed a child printed `ended with exit code 137` with no cause.
4. **Rust change unverified.** The test `ramping_grant_is_charged_by_the_measured_curve` (and `fixed_scope_never_discounted`) in `📏️decision/💳️charge/🧪️tests/🦀️.rs` were never compiled: the file is an integration test but the crate declared no `[[test]]` target, so cargo ran `0 tests`.

## Changes

- **Plateau reclaim (TypeScript, `📏️decision/🟦️.ts`).** `keptHostMegabytesV1` (ramping, non-retaining grants) now takes the smaller of the age-based charge (idle/settled, unchanged, split out as `keptByAgeV1`) and `elasticHostMegabytesV1`: once a grant has a measured peak, at least `elastic.minimumObservations` heartbeats and `elastic.warmupMilliseconds` of age, its charge converges within `elastic.convergeMilliseconds` to what it holds plus the largest of `marginMinimumMegabytes`, `riseFactor` times its steepest recent rise and `curveKeepBasisPoints` of what its class curve still adds. A job that still rises keeps twice its steepest rise; one that grows back is seen at the next heartbeat (the ledger books the larger of charge and resident, and the warden protects meanwhile). The 4679 MB / 1246 MB run-many is charged 1502 MB after 10 minutes. Real measured usage, not the static estimate, therefore drives admission; swap growth is still handled by `hostSwapStopV1` and the warden (not a field of the admission sample, unchanged from the first report).
- **Plateau reclaim (Rust, `📏️decision/💳️charge/🦀️.rs`).** `kept_before_idle` = `kept_by_age` min `elastic`, mirroring the TypeScript.
- **Kill diagnosis (`🏃️process/🏗️build/📜️run-record/🟦️.ts`).** New `runKillDiagnosisV1`: for exit 137 (SIGKILL) and 143 (SIGTERM) it reads the cancel records the warden wrote before signalling for processes below the run's pid since the run started and renders `HostWardenCancelledErrorV1` (English then German: the warden, the kind, pid, owner, megabytes, the reason such as "the host was critically short of memory" / "der Host hatte kritisch wenig Speicher"). `finishRunDirectoryV1` / `finishRunV1` / `finishRunFromEnvironmentV1` append it to the printed line and to the run's `output.log`. No announced kill, other exit codes or an unavailable warden stay unchanged (no invented cause). New optional `wardenDirectory` input for tests. The warden module is loaded on demand, never at startup.
- **Rust test wiring.** `[[test]] name = "charge"` in `📏️decision/📦️packages/🦀️rust/Cargo.toml` points at `💳️charge/🧪️tests/🦀️.rs`.

## Tests (oracle first, language agnostic)

- `📏️decision/💳️charge/🧪️tests/curve-keep.json`: seven new vectors (plateau 1502, convergence 3091, rising job 2846, curve margin 2105, too few observations 4679, no peak 4679, warm-up 4679). The independent Python oracle `curve-keep.py` (standard library) models the plateau rule and gives the same numbers (`python3 curve-keep.py`).
- TS `🟦️.test.ts`: vectors equal oracle equal implementation; new admission test (headroom released after the plateau, taken back when the job rises). Rust `ramping_grant_is_charged_by_the_measured_curve` runs the same JSON including the plateau fields.
- `📜️run-record/🧪️tests/🟦️.ts`: kill diagnosis test (137 and 143 name the warden, both languages, reason, victim, in line and output file; exit 1, an unannounced pid and a cancel before the run stay silent).
- Red first: the plateau vectors failed (4679 instead of 1502) and the diagnosis test failed (no warden text) before the code change.

## Results

- `repo test-file` run-record suite: 11 pass. Charge suite: 5 pass. Regression sweep of 12 host-capacity suites (`elastic-reservation`, `idle-reservation`, `idle-grant`, `overcommit`, `retained-bound`, `growing-holder`, `lend`, `growth-barrier`, `🧪️tests/🟦️.ts`, `easy-backfill`, `elastic-curve` pin, `retained`): all pass.
- `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-capacity-decision` (workspace manifest of the crate: `📏️decision/📦️packages/🦀️rust/Cargo.toml`, workspace `semio-framework-capacity-decision`): builds (the earlier x-contract refusal is gone) and `fixed_scope_never_discounted` and `ramping_grant_is_charged_by_the_measured_curve` pass (2 passed). The earlier unverified Rust change is now verified.
- Observation: during these runs `repo` itself waited 1 to 3 minutes for capacity with a cargo grant of 4027 MB holding about 700 MB, which is the defect.

## Reinstall and promotion

The running `repo` binary and live gate do not carry these changes. The gate reads the sealed snapshot, so promotion of the snapshot is needed for the plateau reclaim (TypeScript) and the diagnosis; the native (Rust) evaluator needs the `repo` binary rebuilt, i.e. `repo run repo-mcp:install` (not done by me). Until then the live status keeps showing the static reservations.

## Not done / limits

- Swap growth per minute is still not an admission input (warden only); needs a sample and schema change.
- Warden victim selection suspending instead of cancelling at danger remains rejected (existing laws).
- The diagnosis is attached where the run is closed (exit 137/143 of the run's own process). A caller that maps a signal-killed child to another exit code is not covered; the 137/143 convention is what `repo` prints.
- The `.feature` TypeScript sweep failures noted in the first report are untouched.

## Changed files (host-capacity unless noted)

- `📏️decision/🟦️.ts`, `📏️decision/💳️charge/🦀️.rs`, `📏️decision/📦️packages/🦀️rust/Cargo.toml`
- `📏️decision/💳️charge/🧪️tests/curve-keep.json`, `curve-keep.py`, `🟦️.test.ts`, `🦀️.rs`
- `🏃️process/🏗️build/📜️run-record/🟦️.ts`, `📜️run-record/🧪️tests/🟦️.ts`
- this report


## Addendum: parent-memory refusal of the raster unit (coordinator defect)

Run `.cache/f/runs/20261208T165119592Z-96417-obfa9j`: `repo cargo ... test -p semio-s-artifact-raster-raster-editor-mounted-tests --lib` ran 3020 s and ended "NOT RUN (capacity)": the broker refused `semio_s_artifact_raster_raster_host` ("compiler needs 3999 MiB, parent grant allows 2048 MiB").

### Root cause

The refusal is the last step of a grant growth that never succeeded. The grant (2048 MiB for one job; the broker budget printed `2.0 GiB` for 1 job and `6.0 GiB` for 3) is smaller than the largest unit, so the broker asks the gate for the 1951 MiB difference (`decideGrantGrowthV1` / Rust `decide`). The law granted growth only when `room = available - floor - interactiveReserve` covered the difference. That counts the interactive reserve a second time: the memory interactive and foreign processes already hold is out of `available` (the warden measured 11340 MB foreign, more than the 4096 MB reserve). Live numbers: 6659 MB available - 3276 floor - 4096 reserve = negative room, so growth waited (15 min per round, queue bound 50 min), timed out as a retryable parent-memory refusal and the unit was retried with the same 2048 MiB grant. Admission of the very same host said "3383 MB spare" for the cargo grant: growth and admission disagreed. Retrying could never succeed, as the coordinator said.

### Change (test first)

- Rule: the reserve is kept back only for the part other processes do not already hold: `room = max(0, available - floor - max(0, reserve - foreign))`. Without a fresh warden state `foreign` is absent and the old rule holds (the vector "without the measured foreign memory ... waits" pins that).
- Vectors `admission/🧪️tests/📈️growth/🔣️.json` (+ schema `foreignMegabytes`): the live raster unit (grow, room 3383), no foreign (wait, room 0), foreign 1000 (wait, room 287), foreign above reserve capped by the floor (wait, room 1724). Independent Python oracle `🐍️.py` updated and agrees.
- TypeScript law `🏔️ceiling/🟦️.ts` (`GrowthHostV1.foreignMegabytes`), port `host-capacity/🟦️.ts` (`growthHostV1`, `createGrantGrowthPortV1.local` reads the warden state via `foreignGrowthBytesV1`).
- Rust `🛤️native/🌱️growth/🦀️.rs` (`Host.foreign_megabytes`, `decide`), port `🛤️port/🦀️.rs` (`read_foreign` of `warden/state.json`, `Native::local`, the `Unbooked` wait), schema constants `wardenStateFile`, `wardenStaleMilliseconds`. New Rust tests `the_live_raster_unit_grows_when_the_foreign_memory_is_known_and_waits_when_it_is_not` and `the_foreign_memory_is_the_fresh_state_of_the_warden_and_nothing_when_it_is_stale_or_missing`; the shared corpus test and the oracle test run the new vectors.
- Not done: sizing the first grant from the largest unit of the plan. The plan's units are not known before cargo runs; the broker grows the grant through admission instead (as the coordinator offered as the alternative), which is now consistent with admission.

### Results

- `repo cargo ... test -p semio-framework-repo-cargo-growth`: 14 passed (including the two new tests, the vectors and the oracle).
- `repo test-file` `admission/🧪️tests/📈️growth/🟦️.ts`: 16 pass, 1 fail: `a partly paid native growth is counted exactly and is not released before compiler settlement` (requested length 1 instead of 2). It does not use the changed rule (injected port, 32768 MB host, no foreign) and the area has uncommitted edits of other agents (`🟦️.ts`, `🧪️tests/📈️growth/🟦️.ts` are modified by others); not investigated further. The new vectors pass in TypeScript.
- Promotion: `SEMIO_REPO_SEAL=promote` done (sealed digest cb38eba22eeedbb4..., 3657 files, promoted 17:59). Install: another `repo run repo-mcp:install` was already running (pgrep) and kept being restarted by others, so I did not start a second one.
- Workaround told to the coordinator: `--parallelism=3` gives the grant 2.0 GiB per job.

### Verification status (end of this session)

- The `--parallelism=3` workaround advice was wrong: admission granted only 1 job ("1 job tokens, memory broker budget 2.0 GiB" again); the grant does not scale with the requested parallelism.
- Rerun of the raster command with `CARGO_INCREMENTAL=0` (log kept in the run folder `20261208T181413902Z-10224-jsdhq0`) was admitted but ended with exit 101 from an unrelated in-flight edit of another agent: `semio-framework-manifest-app-surface` cannot find `🧭️app-scopes/🦀️.rs`. It therefore did not reach `raster_host`. An install (`repo run repo-mcp:install`, started by someone else) was running; the native broker carries the fix only after it ends. Needed: repair the app-surface path, let the install finish (or run `SEMIO_HOST_CAPACITY=off repo run repo-mcp:install` when `pgrep -f "repo run repo-mcp:install"` is empty), then rerun the raster command; expected: "asking the host to grow the grant by 1951 MB" followed by "the memory grant grew".
- Reinstall is needed for the Rust broker (growth law and warden-state read) and promotion for TypeScript (done).

## Addendum: no growth port, parent reservation, worker restart

1. No growth port (`no-capacity-directory`): the cargo session read `SEMIO_HOST_CAPACITY_DIRECTORY` only from the child environment, while the gate resolves it with a default (user cache `host-capacity`). The session now resolves it through the same `host_capacity::directory` (`launch_environment` in `🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs`); test `a_launch_without_a_capacity_directory_override_gets_the_gate_default_and_an_override_wins`.
2. Parent reservation: the broker allowance was `plan.memory_megabytes` (the nominal envelope, 2048 MB) although the launch holds a reservation of 4027 MB in the ledger, so a 3999 MB unit asked the host for 1951 MB it already owned. The allowance is now `compiler_grant_megabytes(plan, reserved)` = max of both (`🎫️gate/🚪️selection/🦀️.rs`, used by `🌡️host-capacity/⌨️command/🏃️run/🦀️.rs`); the broker already subtracts the non-compiler memory. Test `the_compiler_grant_of_a_cargo_launch_is_the_whole_reservation_it_holds_and_never_less_than_its_plan`.
3. Worker restart: a growth worker that ends without booking (e.g. `capacity contract changed` while the install replaces the binary) is a new `Failure::Exited` and is started again until the wait ends, also beside a parent; only a wrong answer or an unattested booking stays an unverifiable parent (`Refusal::Authentication`). Tests in `🌱️growth-client/🧪️tests/🦀️.rs` (9 pass).
4. Peer compile fixes: `.clone()` of `cargo_history` and `request` in `🌡️host-capacity/⌨️command/🏃️run/🦀️.rs`.

### Verification (installed generation a48f86cd)

The raster command passed `raster_host` (run 20261208T195942120Z-44027-q3l34f): the unit still waited about 2 min for 1951 MB because this launch was admitted reduced (1 of 2 jobs, "host cannot carry more right now"), so its reservation was not the 4027 MB asked for and the growth was legitimate. `raster_host` compiled and the test ran; it then failed outside capacity (`mounted-boot-laws` WorkLimit, 32768 turns).

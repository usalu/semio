# Capacity Grant Cap For Oversized Cargo Units

Read-only diagnosis. No repo source was edited and no git command was run.

Observation: `repo cargo --store=shared --configuration=prototype --parallelism=2 -- test ...` in the hub crate `🌎️hub/🧩️compositions/🗄️stdio/📦️packages/🦀️rust` refuses `semio-s-artifact-stdio-pdf` (demand about 5.9 GB, granted about 3.1 GB, host 16 GB with about 7 GB available), waits 15 minutes and ends `NOT RUN (capacity)`. It repeats on every run.

Short answer: this is a bug, not designed starvation. The documented law says a unit that fits the machine is never refused for memory that is only not free now; it runs alone at the bound or waits with the admission door held. The growth path instead times out into a terminal `parent-memory` refusal, and a stored prediction makes the next run start the same way.

Root path used below: `🧰️framework/🔨️modules/🏃️process/` (abbreviated `PROC/`), and `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/` (abbreviated `LIB/`).

## 1. How the grant is capped

There is no fixed per-unit cap. The grant a Cargo build receives is bounded by the host's free memory above a floor and an interactive reserve.

Host gate, `PROC/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts`, `decideHostCapacityV1` (about line 574):

- `floor F = clamp(total * floorBasisPoints/10000, floorMinimumMegabytes, floorMaximumMegabytes)`, with floorBasisPoints 2000, bounds 1536 to 4096 (`LIB/🔣️policy.json`, `hostCapacity.memory`).
- `cap = total - F`.
- `R = interactiveReserve = clamp(total * 2500/10000, 2048, 8192)` (`hostInteractiveReserveMegabytesV1`, line 158).
- `unmanaged U = max(host.unmanagedMegabytes, R)`.
- `share = cap - U`.
- `observed = available - F - unrealized`.
- `budget = floor(share * budgetBasisPoints/10000) - committed` (budgetBasisPoints 10000).
- `binding = min(observed, budget)`; a request is admitted into that room.

For the reported host (total 16384 MB): F = 3276, R = 4096, holdable ceiling = 16384 - 3276 - 4096 = 9012 MB. With about 7168 MB available, `observed` is about 3892 MB before unrealized memory of other grants, which matches the reported 3.1 GB grant. The grant is therefore capped by free memory above the floor, not by a unit rule.

Cargo request sizing, `PROC/🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts`:

- `boundCargoRequestV1`: `perJobMegabytes = max(request.perJob, cargoUnitMegabytesV1(subcommand), peakHint)`; `minimumMegabytes = fixed (1536) + minimumJobs * perJob`.
- `cargoUnitMegabytesV1`: `subcommandUnitMegabytes` has only `check` (640), so `test` uses `typicalUnitMegabytes` = 1088.
- `cargoReducedStartMegabytesV1` = orchestration floor 1024 + unit 1088 = 2112 MB. After `wait.headOfLineMilliseconds` (300000 ms) a build is admitted with what is free when that is at least the reduced start. This is the path that yields a small grant such as 3.1 GB, which then has to grow.
- `cargoPeakHintOfLineageV1` reads the remembered peak of the package and raises `perJob` to it (the feedback loop in section 4).

Unit growth, `PROC/📦️artifacts/🏗️native-build/🎟️admission/🏔️ceiling/🟦️.ts`:

- `hostHoldableMegabytesV1` (line 156) = floor((total - floor - interactiveReserve) * budgetBasisPoints/10000) = 9012 MB on this host.
- `decideGrantGrowthV1` (line 162): need <= grant gives `fits`. For need <= holdable it returns `grow` if `extra <= room`, `step` if a step can be booked, and otherwise `wait`. `room = max(0, (available - floor) - max(0, interactiveReserve - foreign))`, which is 0 here (3892 - 4096 < 0). The verdict `alone` is reached only when need > holdable, so a unit that fits the host never gets `alone` on a single machine.

Broker, `PROC/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts`:

- `growParent` (line 955): on `wait` it asks the host for the extra memory (`port.acquire`), waiting `growth.waitMilliseconds` = 900000 ms (15 minutes; `🎟️admission/🧬️schema/🔣️.json`, `growth`) plus `growthGraceMilliseconds` 30000.
- On timeout (line 986): `return { kind: "refused", reason: "parent-memory", allowanceBytes: allowance, waited: true }`.
- The serial fallback is skipped for a waited refusal (line 1114: `cold && refusal?.waited !== true`), so the unit is never run alone after the timeout.
- Refusal reaches the Cargo wrapper as exit 75 (`🔁️refused-unit/🟦️.ts`, `PARENT_MEMORY_EXIT_V1`). `settleRefusedUnitV1` prints `NOT RUN (capacity, retry later)`. The gate's text is in `LIB/🚉️land/📖️texts/🔣️.json` (`NOT RUN (capacity)`), and the test-file runner in `LIB/🔬️test-file/📖️texts/🔣️.json`.

## 2. Can an oversized unit ever be admitted?

Not in this path, and the cause is the code, not the host.

- The law in `🎟️admission/🧬️schema/🔣️.json` (`bounds.description`) says: "a unit that waits longer than `queueMilliseconds` is refused only when it can never run: its estimate is above the whole physical memory (`beyond-host`) or the memory grant of its build cannot carry it (`parent-memory`)" and "a unit that fits the machine is never refused for memory that is only not free now: at the bound (and after the stall) it runs alone, it holds the admission door ... and waits ... until the free memory reaches its estimate".
- Here the unit fits the machine (5942 MB <= holdable 9012 MB), so by that law it must not be refused with `parent-memory`. It can run once free memory reaches its estimate, which is possible because holdable is larger than need.
- The code instead maps "the growth did not come within 15 minutes" to the same terminal reason that means "can never run". The `wait` verdict has no escape to `alone` on a single machine (see section 1), and the timeout does not fall back to the serial path.
- So this is starvation by a bug: no path admits the unit within the window, and the refusal is not a fact about the unit.

## 3. Is 5.9 GB plausible?

Probably not as a measured peak. It is probably a cold forecast that was never corrected.

- Cold model, `🎟️admission/🟦️.ts` `predictPeakBytesV1` (line 284): `coldBaseBytes (644245094) + coldBytesPerKloc (41943040) * kloc`. About 5.9 GB corresponds to a crate of roughly 125 to 140 kLOC. I did not measure the crate's line count.
- Measured peaks recorded for this crate family in the unit-ceiling schema (`🏔️ceiling/🧬️schema/🔣️.json`, `carving`): `semio_s_artifact_stdio_pdf` host 2472 MB, `..._pdf_schema_5` host 3178 MB, `..._pdf_model` wasm 3525 MB, `..._pdf_model_graphics` wasm 2059 MB. The largest recorded peak for any stdio-pdf unit is about 3.5 GB, so 5.9 GB is about 1.7 to 2.4 times the measured values.
- The 16 GB class sets `libraryMegabytes` 1536 and `finalMegabytes` 4096 (`🏔️ceiling/🧬️schema/🔣️.json`, `classes.16g`).
- No `cargo-peak-hints` directory exists under `/Users/ueli/Documents/semio/.cache`, so I could not confirm a stored hint from this read.

## 4. Why it repeats every run

`🎟️admission/🟦️.ts` line 1135 calls `leaveHint(request, predictedBytes)` after a refusal, and line 1098 after a growth. `leaveHint` writes `Math.ceil(predictedBytes / 1048576)` through `writeCargoPeakHintV1` (`cargo-grant/🟦️.ts`, line 192). That write keeps the largest value (`known >= megabytes` returns early). The next Cargo sizing of the package reads it (`cargoPeakHintOfLineageV1`) and prices every job at 5.9 GB, so the same prediction is refused again. A prediction is stored as if it were a measurement.

## 5. Verdict and proposed minimal fix

Bug: yes. Two defects:

1. A fitting unit that times out waiting for growth is refused (`parent-memory`, waited) instead of running alone or holding the door. Violates the documented law.
2. A predicted or cold peak is persisted as a measured peak and never corrected, so the refusal repeats.

Minimal correct fix:

- In `growParent` (`🎟️admission/🟦️.ts`, around line 986), when the answer is `timeout` and `need <= hostHoldableMegabytesV1(local)`, do not return a `parent-memory` refusal. Instead keep the wait cancellable with progress, and hold the admission door (no other unit of this build starts) until the host's free memory above floor reaches the unit's estimate. This is the option "wait for a full-host grant". Only when `available >= need + floor` and this broker runs nothing else may the unit run alone (the warden still governs it by its budget), which is the option "admit alone when idle". The first option is safer on a 16 GB host because running 5.9 GB alone against about 7 GB free invites warden cancellation.
- Keep `parent-memory` only for `need > holdable` (the unit can never run on this host), as the law states.
- In `leaveHint` (line 715 and call sites 1098, 1135), write only measured peaks from finished units (resident memory from telemetry), never the predicted value, and let a measured value replace an older one rather than only raising it.
- Tests: add one language-agnostic case to `🎟️admission/🧪️tests` with a growth port that times out and `need <= holdable`; expect no `parent-memory` refusal and a waiting or alone outcome. Add one case for the hint: a refusal must not write a hint.

Secondary observation, not the blocker: `decideGrantGrowthV1` subtracts the interactive reserve from free memory above the floor when it computes `room`, which can make `room` zero on a laptop with about 7 GB free. The `wait` verdict still acquires from the host gate, so this does not block by itself. The host gate's real decision for the growth request depends on unrealized memory of the running grants; I did not replay it with a live host sample, so the exact blocking term is not confirmed.

## Key locations

- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts`: `decideHostCapacityV1` (line 574), `hostFloorMegabytesV1` (185), `hostInteractiveReserveMegabytesV1` (158), `hostRequestNeverFitsV1` (787), `unsatisfiableHostRequestV1` (841).
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts`: `boundCargoRequestV1`, `cargoReducedStartMegabytesV1`, `writeCargoPeakHintV1` (192).
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏔️ceiling/🟦️.ts`: `hostHoldableMegabytesV1` (156), `decideGrantGrowthV1` (162).
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts`: `predictPeakBytesV1` (284), `leaveHint` (715), `growParent` (955, timeout refusal 986), serial fallback (1114), refusal emission (1135).
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json`: `growth.waitMilliseconds` 900000, `bounds` law.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json`: `hostCapacity` (floor, interactive reserve, operations, `test-file`).
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔁️refused-unit/🟦️.ts`: `settleRefusedUnitV1`, `PARENT_MEMORY_EXIT_V1`.
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏔️ceiling/🧬️schema/🔣️.json`: `carving` measured peaks, `classes.16g`.

## 6. Fix (implemented)

Root cause: (a) `growParent` mapped a growth timeout to the terminal `parent-memory` refusal and the serial fallback skipped waited refusals; (b) `leaveHint` wrote the predicted peak of a growth or refusal as a peak hint, so a cold forecast (5.9 GB for `semio-s-artifact-stdio-pdf`) priced every later Cargo sizing and the same refusal repeated.

Design (matches the documented `bounds` law: a unit that fits the machine is never refused for memory that is only not free now; it holds the admission door and waits, cancellable and with progress, until the free memory covers its estimate):
- `growParent` returns `{kind:"timeout"}` when the gate answers `timeout`. Authentication and cancelled answers keep their refusal.
- The admit path then queues the unit with `forced` (it holds the door: nothing is admitted ahead of it) and `serial`, its grant-clamped charge, and `roomBytes`, the unclamped estimate. `availableFor` ignores the `granted` and `alone` shortcuts for such an entry and requires free memory above the margin to cover `roomBytes` (strict finals too). Heartbeats, held-progress lines and socket close (cancellation) work as for every waiter; the watchdog never expires it because its charge fits the grant. The stalled-head rescue also treats a timeout as serial.
- The text for `growth.timeout` (en/de) now says it holds the door and runs alone.
- Terminal refusals: a growth timeout is never one. `beyond-host` / `no-host-fits` (estimate above the holdable memory with no machine of the fleet fitting, or above total memory) still name the unit, estimate and largest holdable memory. The portless / unknown-host `parent-memory` refusal is unchanged (the broker cannot know the host) but no longer writes a hint.
- Hints: `rememberPeak` is called only on `done` with exit 0, with the measured peak (`unitPeakBytesV1`). The three forecast/refusal writes are removed. Schema and docstring of `peakHints` say so.

Files:
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts`
- `.../🎟️admission/🧬️schema/🔣️.json` (timeout texts)
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts` (docstring), `.../🦀️cargo-grant/🧬️schema/🔣️.json` (`peakHints.reasoning`)
- New `.../🎟️admission/🧪️tests/🧱️grant-timeout/` (`🔣️.json` 3 fixture rows: oversized cold forecast with smaller measured peak served serially, growth timeout holding the door then running alone once memory frees, estimate above the whole host refused; `🐍️.py` independent oracle; `🟦️.ts`)
- Updated `.../🧪️tests/📈️growth/🟦️.ts` (timeout now admits; no-port refusal leaves no hint) and `.../🧪️tests/⌛️deadlines/{🟦️.ts,wasm-cases.json}` (two timeout rows now run alone at once instead of refusing)

Tests (bun, per file): grant-timeout 5 pass; growth 17 pass; deadlines 10 pass; waits 10, watchdog 11, parent 8, overhead-livelock 6, available/broker 26, probe 4, beyond-host 2, artifact 13, scheduler 13, protocol 17, cargo-grant 23 pass (1 skip), all other admission files pass. `repo typecheck --local` on the four touched source/test files: 0 errors.
Pre-existing/unrelated failures seen (not touched by this change): scheduler proof (1), lto-schema (1), replay fleet-tier (1), tokens (4, "Original compiler ingress requires the repository launcher"), tests/🟦️.ts and holder (cargo builds), and host-capacity decision tests (2, other agents' area), fair-admission.

Stale hints: `SEMIO_HOST_CAPACITY_DIRECTORY` is `/Users/ueli/Library/Caches/semio/host-capacity`. It holds no `cargo-peak-hints` directory (and none exists under `.cache` or `~/Library/Caches`), so no forecast hint file for the pdf crate existed on this host and none was removed.

## 7. Follow-up: why the 2026-12-15 hub run still refused (run 20261215T131948596Z-90133-smejsf)

Finding: the fix was correct in source but not live. `repo rustc` is the native generation binary `~/.local/share/semio/repo/g/86a11301e69e.../repo` (built 2026-12-10, `current.json` mode `release`), and that binary embeds the TypeScript admission broker. `grep -a` on it finds the old `growth.timeout` text ("the host may be busy, retry or use a fleet worker") and not the new one ("runs alone once the free memory covers its estimate"), so the 15 min growth wait ended in the old terminal `parent-memory` refusal (retryable, no `"retryable":false` suffix: the refusal came from the waited `growParent` path, not from the no-port path, which would print "NOT RETRYABLE"). The "920 s wait" before the refusal fits the 900 s growth wait. The other candidates are excluded: the broker has a growth port (`grantGrowthPortV1` in `🏗️artifact/🟦️.ts`), and the Rust side (`🦀️.rs`, line 571 to 572) only formats the wire refusal.

How generations are rebuilt: `repo run repo-mcp:install` publishes a verified native generation from the source snapshot and moves `current.json` to it (`reinstall-last.json` / `reinstall.log` hold the last self-reinstall). Nothing rebuilds it on a source edit, so every broker change needs this install before a cargo run sees it.

Attempt: I ran `repo run repo-mcp:install` once (agent session). It failed after 3733 s with exit 1: its own release cargo build waited in the capacity queue ("cargo-growth: need 2048 MB, short by 2239 MB, behind repo-mcp:install (running, 5 job(s)), root:dev mcp stdio") because another repo-mcp:install of another agent held the host; `reinstall-last.json` says `ok:false`. `current.json` still points to generation 86a11301e69e (old). Not retried in parallel to respect the two-job host limit.

Needed to go live: one completed `repo run repo-mcp:install` (nothing else changes in source). Check afterwards: `grep -ac "runs alone once the free memory covers its estimate" ~/.local/share/semio/repo/g/<current generation>/repo` must print 2.
Expected behaviour in the exact scenario (grant 3094 MiB, estimate 5876 MiB, 16 GB host, about 7 GB available): growth times out after 900 s, the unit queues forced with `roomBytes` 5876 MiB, holds the door and is admitted by the waited-out rule (calm warden, nothing running, 180 s, available at least 5876 MiB) or at once when spendable memory covers it; its measured peak (1.6 to 3.5 GB) becomes the hint and the history for later runs.

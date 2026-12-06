# Audit A40 (wave 1206): why the H403 landing train refuses stages red

Read-only audit, 2026-12-06 ~02:45 CET. Sources: `T/🗑️generated/H403/train.log`, `T/🗑️generated/H403/land-B*.json` (structured results, the authority for gate status and seconds), `T/🗑️generated/H403/land-B*.txt` (raw logs), `T/🧰️scripts/H403/{land-batch.sh,batch-end.py,pick-batch.py}`, `T/🧰️scripts/H403/queue.txt`. Paths below are relative to `T` unless absolute.

## Summary (ranked root causes)

1. **Rust gate is capacity-starved and every capacity failure is booked as a red.** In all 24 runs where rust actually ran (`status` failed/unverified), it failed; median 3494 s, max 5512 s. The dominant error is `capacity [capacity] waiting Ns for test-file: not enough free memory (need 9883 MB ...)` (87 rust entries across batches, 2 batch files show it directly), plus `Cargo workspace path escapes repository` (29 entries). `batch-end.py:10-19` (`capacity_only`) excuses a refusal only if *every* non-passing row is `NOT RUN (capacity)`, `is not a verdict on the change`, a `Rust gate:` line or red-on-live. Any other row (e.g. another stage's test name) turns the whole stage into `DONE rc=1 ... red`, a terminal state with no restage. FO1e, SR2j (B194547) and H440i, N7g, CL1b, S2b, FS1b (B094316) were refused this way although their rust failure was infrastructure.
2. **Cumulative gates attribute every failing test to every stage in the run (guilt by association).** Each stage in a batch receives the run-wide `tests` list. In B194547 the `tests` gate of FO1e and of SR2j is the same 20-entry list (`land-B194547.json`, FO1e/SR2j gates). The refusal text "the failing gates ... name its files" then refuses any stage whose own file appears in that list, including files that are only red on the live tree (see 4). FO1e was refused although its only failing file (`remote-cache/store/tests/pressure-relief`) is tagged "red on the live tree too, not caused by this stage" and its rust failure is infrastructure.
3. **Bisection refuses stages without ever testing them alone.** B194547: run 1 = 6 stages (`land-B194547.txt:8`), run 2 = `TG2b+JH1d+FS1+FS2a` (`:23686`); FO1e and SR2j were dropped between run 1 and run 2 with no solo verdict. B094316: run 1 = 6 stages, run 2 = `F1a2` alone (`land-B094316.txt:12016`); the other five were refused with no solo run. The bisection that did run isolated the real culprit correctly (B194547: `[TG2b,JH1d]` failed, `[TG2b]` passed, `[TG2b,FS1]` passed), so the search works, but the pre-filter that drops stages before testing them refuses innocent stages.
4. **Baseline (live) reds are not subtracted before the stage-to-file naming.** The gate itself records them: `live-reds.json` (named in every "red on the live tree too" line), e.g. FO1e tests gate has 15 such entries, 5 of them with stage-owned files. They are reported as failing in the cumulative run and then used for refusal. Fix: compare against the live baseline before naming files.
5. **Infrastructure defects in the cargo/cache path and the live tree.** (a) `Cargo workspace path escapes repository: ../../warm-0/Cargo.toml` (29 rust entries; B094316 F1a2 solo: `rust failed 4411.7`). `land-batch.sh:10` sets `SEMIO_LAND_CACHE=$HOME/.l-H403`, outside the repository, and the cargo workspace is referenced relative to the repo; this is the most likely cause, not verified in the code. (b) `N files used by this command changed on the live tree while it ran` (5 batch files; FS2a: "12 of the 194210 files ... changed"; B094316 F1a2: "62 of 193739"). The replica daemon copies the live tree every second, so a cargo run over a 190k-file snapshot is invalidated by normal peer edits. (c) `typecheck.compiler.timeout {"seconds":600}` (2 batch files; B094316 H440i typecheck "unverified", 668 s).
6. **Tests gate capacity waits.** 145 `tests:capacity` entries across batches. B094316 H440i tests gate: 15 test files `NOT RUN (capacity): no capacity grant within the 2700 s the gate waits in total`, with `waiting 10800s for test-file: swap is crowded and worked while memory is short`. Tests gate wall time was 12110 s for H440i and 7419 s for FO1e, against a median of 252 s over 91 runs.
7. **Real stage-caused reds exist but are few.** JH1d (B194547): `a subcommand lists only the options it reads and the examples that belong to it [green on the live tree: caused by this stage]` (`land-B194547.json`, JH1d tests gate). Confirmed by bisection (`[TG2b,JH1d]` failed). SR2j's six `[green on the live tree: caused by this stage]` tests are tagged as its own, but SR2j was never tested alone, so the attribution is unconfirmed. B094316 invocation test "a declared grant is issued to a bare file, accepted beneath a parent carrying it and refused otherwise [green on the live tree: caused by this stage]" has an **empty owner list** (no stage in the batch writes its file), so the blame cannot be assigned from the batch.
8. **Train driver orphaned batch B014749 (see section 4).** Its six stages are neither in the queue nor in `train.log` as DONE/REQUEUE, so they are lost until someone restages them.

## 1. Per-gate timings (last ~12 readable batches and solos)

`train.log` holds only START/END/DONE lines, no per-gate timings. Timings come from the `gates[].seconds` in `land-*.json` (all readable files, 91 gate runs per gate except rust):

| gate | runs | median s | max s | failed | unverified | note |
|---|---|---|---|---|---|---|
| debug-lines | 90 | 0 | 0 | 2 | 0 | cheap |
| dangling-imports | 91 | 0 | 2 | 0 | 0 | cheap |
| limits | 93 | 0 | 154 | 0 | 0 | 154 s in B094316 |
| typecheck | 86 | 181 | 1512 | 28 | 5 | 600 s timeout in 2 batches |
| rust | 24 | 3494 | 5512 | 24 | 7 | skipped in most landings (no Rust touched) |
| suite-law | 91 | 255 | 2835 | 7 | 0 | red-on-live noise |
| tests | 91 | 252 | 30682 | 46 | 1 | capacity waits dominate the tail |

Last 12 readable batches, gate status per stage (`land-*.json`):
- B194547 (landed TG2b, FS1; 4 refused): rust `failed` 5512 s (FO1e), 13796 s wall; tests `failed` 7419 s (FO1e); JH1d tests 155 s; FS2a rust 370 s, tests 110 s.
- B094316 (refused 5, requeued 1): H440i typecheck `unverified` 668 s, rust 5369 s, tests 12110 s; N7g/CL1b/S2b/FS1b the same cumulative numbers; F1a2 solo: rust 4412 s, tests 30682 s (`not verified ... managed tool rust`).
- B160034, B214845, B193013, B095418, B110101, B145710, B160451, B115344, B103226, B023046: typecheck 170 to 1500 s, rust `failed` or `unverified` where Rust was touched, tests 150 to 9000 s, mostly from the same capacity waits.

A batch's wall time is dominated by the rust and tests gates in the cumulative run: B194547 4.8 h (19:45 to 00:38), B094316 about 16 h wall (09:43 Dec 5 to 01:47 Dec 6).

## 2. B194547 and B094316: exact failures

### B194547 (landed TG2b, FS1; refused FO1e, SR2j, JH1d, FS2a)

| stage | refusal in train.log | classification | evidence |
|---|---|---|---|
| FO1e | `Refused ... (red) the failing gates (rust, tests) ... name its files` | (c) rust infra, plus (b) of SR2j in the shared tests list, plus red-on-live file of its own | rust 5512 s: `cargo itself failed, no crate is to blame ... semio-framework-repo-cas-status: exit 1 Collector image-slack freed 0 B`; tests lines include `pressure-relief/...: red on the live tree too, not caused by this stage (2 failing test(s): a projected write at the reserve frees an eligible cache entry ...)` |
| SR2j | `... name its files` | (b) unconfirmed, never tested alone | six tests tagged `[green on the live tree: caused by this stage]`: `selected tools role maintenance binding is exact physical preservation only`; `default Cargo known Source and private policy drift never end a selection in flight`; `physical group implementation rows name every source with its exact digest`; `neutral actual portable graph consumer admits shared inventory DATA and binds its authority`; `actual lease admission refusal retains bounded context and genuine continuation`; `an unreachable, hanging or unauthorized remote cache keeps the Nx run local ...` (owner list empty for the last two) |
| JH1d | `... failed: tests` | (b) real, confirmed by bisection | `tests: .../⚙️operations/🧪️tests/🟦️.ts: 1 failing test(s): a subcommand lists only the options it reads and the examples that belong to it [green on the live tree: caused by this stage]`; typecheck also has `door/📜️script.ts: 1 type error(s) on the live tree too (TS2345)` (baseline) |
| FS2a | `... failed: rust` | (c) infrastructure, FS2a's own tests pass (110 s) | rust 370 s: `Internal error: Cargo workspace path escapes repository: ../../.l-H403/o/3f08/warm-1/Carg...`, `12 of the 194210 files this command used changed on the live tree while it ran`; `typecheck: 1 type error(s) on the live tree too (TS2352)` (baseline) |

Bisection record (`batch-end.py` run output, `land-B194547.txt:8, 23686, 24994, 26133, 26966, 27945`): run 1 `TG2b+FO1e+SR2j+JH1d+FS1+FS2a` failed; run 2 `TG2b+JH1d+FS1+FS2a` failed; run 3 `TG2b+JH1d` failed; run 4 `TG2b` passed; run 5 `TG2b+FS1+FS2a` failed; run 6 `TG2b+FS1` passed.

### B094316 (refused H440i, N7g, CL1b, S2b, FS1b; F1a2 requeued capacity 1/3)

| stage | classification | evidence |
|---|---|---|
| H440i (the same cumulative gate result is copied to N7g, CL1b, S2b, FS1b) | (c) capacity/infra for rust and typecheck; tests partly (c) and partly unverified (b) | rust 5369 s: `cargo itself failed ... semio-os-flow +23: capacity [capacity] waiting 84s for test-file: not enough free memory (need 9883 MB; -16 MB spare = 14047 MB available - 4096 MB floor - 7162 MB reserved ...; load 47.98; 5 running, 0 ahead)`; typecheck `NOT VERIFIED, host budget (668.09 s) expired` (`land-B094316.txt:235`) |
| H440i tests, warden (its own file) | timing-sensitive, cannot be assigned from JSON | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🟦️.ts: 2 failing test(s): MOUNTED: a pinned rustc and a cargo test binary ... are subjects and are suspended by the ladder ...; MOUNTED: real children are suspended, resumed and killed by the ladder ...`; raw log: `error: resumed on the third calm tick` (`land-B094316.txt:3622`), `error: the cargo test binary is stopped although no root is among its ancestors` (`:3636`). Ran under load 48 to 68 with swap crowded; H440i itself touches these files |
| H440i tests, invocation | (b) claimed, owner list empty | `🧰️framework/🔨️modules/🏃️process/🧪️testing/📥️invocation/🧪️tests/🟦️.ts: 2 failing test(s): (unnamed); a declared grant is issued to a bare file, accepted beneath a parent carrying it and refused otherwise [green on the live tree: caused by this stage]`; no stage in the batch writes that path |
| H440i tests, 15 files | (c) not run | `NOT RUN (capacity): no capacity grant within the 2700 s the gate waits in total (its capacity deadline), no test ran and nothing failed` |
| F1a2 (requeued) | (c) rust infra | rust `failed` 4412 s: `semio-s-artifact-mathematical-equation-schema: exit 1 Internal error: Cargo workspace path escapes repository: ../../warm-0/Cargo.toml (reference 8a627ea1)`; tests `not verified ... managed tool rust` |

No batch-level run isolated any of the five refused stages: run 1 = all six, run 2 = F1a2 alone (`land-B094316.txt:12016`).

## 3. Does the bisection isolate the culprit?

Partly. It did isolate JH1d (real red) and separated FS2a's infrastructure failure from the passing stages (B194547). It does not isolate in B094316: after run 1 it dropped five stages without a solo run, so five refusals are unverified. In B194547 it dropped FO1e and SR2j before run 2 without testing them. Both batches therefore refuse innocent stages that only shared a cumulative run with a red one, which is the pattern the question asks about. The batch cannot tell a stage's own red from a red it inherited, because every stage receives the run-wide failing list (cause 2).

## 4. B014749 state

- Started 01:47:49 (`train.log:1452`): `repo land batch --rebase TG4 OV1b SW1 DG1a GR1s2 N4e`.
- `land-B014749.txt` (last write 02:04) shows `suite-law: no fleet worker verified it (cancelled: ); running here`, then `Cancelled; nothing was applied` twice (lines 191 to 194). The rust gate of run 1 had already ended in `cargo failed before a crate could be judged` after 348 s (`Rust gate: group 1 ... Internal error: Cargo workspace path escapes repository`).
- `land-B014749.out` is empty; no `repo land` process is running (checked 02:40 CET).
- `train.log` has no `END B014749` and no `DONE` for its six stages, so `batch-end.py` never ran.
- `queue.txt` no longer contains TG4, OV1b, SW1, DG1a, GR1s2 or N4e (the queue was rewritten at 01:47, the batch start). The six stages are therefore lost from both queue and log, and need restaging by hand.
- Current state: cancelled and orphaned, not running. Duration about 16 min before cancellation.

## 5. Queue blockers

- `queue.txt` has 206 entries.
- HOLD markers: 12 entries carry `HOLD-*` (H445A0p, H445Bd, H448a11, LT2c, WM1, GI1j, TY2g, N7f, SA1i, F3f, SC1b, N3g).
- Refused and still queued: 2 (H388f4c, N9c). Refused and no longer queued: 114 of 117 unique refused ids in `train.log` (`DONE rc=1`). One refused id later landed (`DONE rc=0`).
- Entries with a direct dependency on a refused stage: 19 (e.g. SI1g, LR2b, H444d, HR1c, FS2d, CS1b, CB1b, N9c, CL2b, N7f, FV2b3, FX5c, FX13c).
- Transitively blocked by a HOLD or a refused stage: about 145 of 206 (61 free). Caveat: 36 dependencies are neither queued nor landed in this log and may have landed earlier; they count as blocked here.

## Recommended fixes (ranked)

1. **Classify infrastructure before refusing.** Any rust `cargo itself failed` / `capacity` / `escapes repository` / `changed on the live tree` / `typecheck timeout` must be `REQUEUE ... infra`, never `DONE rc=1 red`. Replace `capacity_only` (batch-end.py:10) with a per-gate cause field from the land tool, not a text match.
2. **Per-stage verdicts, not cumulative.** Refuse a stage only on a solo red (or a red that persists in the stage's own tests after removing the other stages' files). Never drop a stage from a bisection without running it alone; a stage dropped without a verdict is requeued, not refused.
3. **Subtract the live baseline before naming files.** Use `.cache/f/land-baseline/live-reds.json` to exclude red-on-live entries from the failing set before the "name its files" rule runs.
4. **Fix the cargo workspace path.** Keep `SEMIO_LAND_CACHE` (land-batch.sh:10) inside the repository or make the workspace reference relative to the cache root; reproduce with `Cargo workspace path escapes repository` to confirm.
5. **Stop live-tree churn from invalidating a snapshot.** Gate on the immutable snapshot (`Result is bound to source snapshot sha256:...`) and do not fail on peer edits; or keep the snapshot lock for the gate duration.
6. **Capacity admission for rust and tests.** The 9883 MB per test-file need against a 4096 MB floor starves the gate; run rust with an explicit memory reservation or serialize it, and make a capacity timeout a requeue (already implemented as `REQUEUE capacity`, but not reached because of cause 1).
7. **Make the driver crash-safe.** On cancel, write `END id rc=130` and the six `DONE`/`REQUEUE` lines; never remove queue entries until `batch-end.py` has run. Restage B014749's six stages by hand (TG4, OV1b, SW1, DG1a, GR1s2, N4e).
8. **Owner-less failures**: a failing test whose file no stage in the batch writes must not be attributed to a stage; mark it as baseline-unknown and requeue the batch with that stage removed.
9. **HOLD markers** (12 entries): owners must decide; they currently block about 60% of the queue.

## Open questions (not answered by the logs)

- Whether the cargo `escapes repository` error is caused by `SEMIO_LAND_CACHE` placement (suspected, not reproduced).
- Whether the H440i warden MOUNTED tests are timing flakes under load or real regressions (both stage files and load were present; not isolated).
- Whether the SR2j attribution holds (never run alone).

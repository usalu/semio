# Why idle workers refuse single test files (29 December 2026, 02:16 to 02:39)

Read-only. **Measured** = a live file, the scheduler status or `runs.jsonl`. **Read** = source. **Inferred** = my conclusion, not observed.

`B` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution`,
`H` = `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity`.

## Short answer

1. "not ready for gate work" is not a readiness problem. It is `need.admits === false`, and that one boolean folds five conditions together, plus a sixth: the scheduler sets it false itself after any momentary refusal until the next report (`refuseGate`, `B/🗓️scheduler/⚖️placement/🟦️.ts:50-53`, called at `B/🗓️scheduler/🟦️.ts:671`). (read)
2. By elimination the term that is false is normally `ledger.roomMegabytes > 0` (or the `refuseGate` shadow). Draining, compiler, disk and CPU load do not explain it on m10, m16, m22; on m21 load explains part of it late in the window. (inferred)
3. "Room 0" means: the lease could not hold even 512 MB. The sentence that would name why (`ledger ... (limit)`) is never reached, because `admits` is checked first. (read)
4. The counts overstate "not ready": the hub's classifier matches other machines' text. (measured and read)

## 1. The five conditions of `admits` (`B/🛰️agent/🟦️.ts:97`)

11 samples, one per minute, 02:27:50 to 02:37:52 (measured).

| condition | m10 | m16 | m21 | m22 |
|---|---|---|---|---|
| `!draining` (scheduler status) | holds | holds | holds | holds |
| `ready` = compiler watch (`B/🛰️sidecar/👷️agent/🟦️.ts:197`), **not** `ready.json` | holds (inferred) | holds (inferred) | holds (inferred) | holds (inferred). `ready.json` said `ready:false` 02:27-02:31 (readiness loop: missing module `🔑️repeated-keys`), a different thing |
| disk: host free GB (all 10 slots need 3 + 10 x 0.5 = 8 GB) | 24-25 | 38-40 | 66-70 | 28-29. Work volume not measured |
| not saturated (load >= 15 on 10 cores) | holds, max 7.0 | holds, max 10.0 | **fails at 02:36:51 (20.3) and 02:37:52 (15.6)** | holds, max 9.6 |
| ledger room > 0: samples where the arithmetic **upper bound** is below 512 MB | 2 of 11 | 0 of 11 | **9 of 11** | 3 of 11 |

m07 and m18 (for comparison): upper bound never below 915 MB.

The published `need.ledger` cannot be read from the hub: `/status` omits it, and the `fleet` source of `repo fleet status --origin` failed with `Closed fleet load required: ... $.machines[1].refusals[0].cause: value is not in enum` (measured; a separate bug worth a fix).

Physical situation of the same samples (measured): m10 was at pressure `warn` and swapping out 17-37 MB/s in 5 samples (the stop is 16.4 MB/s). Its refusals then are **right**. m21 and m16 had normal pressure most of the time.

## 2. The ledger sum

Read, for a lent request (`evaluateHostCapacityV1`, `H/📏️decision/🟦️.ts`):

    room <= min(observed, budget) - light lane - what local waiters take or hold back
    observed  = available - pressure charge - floor 2457 - sum(booked - observed, per grant)
    budget    = 13927 - max(16384 - available - grant trees, 4096) - sum(booked)
    charge    = min(1228, max(0, swap used - 4096) / 2)          (0 in every sample of m16 and m21)
    lane      = up to 1024, lost to a lent job only while a small local request waits or a local grant <= 1024 MB is younger than 300 s
    waiters   = a waiting local interactive/batch/tooling request: refused if need > drainable - that need - all lent grants

The published figure is then found by bisection in 64 MB steps between 512 and 16384 (`B/🛰️agent/🎟️lease/🟦️.ts:30-41`); below 512 it is 0.

**m21, 02:27:50** (measured inputs):

| term | MB |
|---|---|
| available 4704 - floor 2457 | 2247 |
| not yet resident: unobserved `command` grant (books 1024 of 1500, no reading for 700 s) | -1024 |
| not yet resident: graph service 128, `unadmitted-run` 85, cargo growth 0 | -213 |
| observed room | 1010 |
| budget: 13927 - 6312 unmanaged - 5105 booked | 2510 |
| upper bound (no young lane grant) | **1010** |

One minute later: not yet resident 2788, upper bound **-781**, so room 0 and "not ready", although 2007 MB were physically free above the floor.

**m16, 02:27:50**: 5524 - 2457 = 3067; not yet resident 210; upper bound **2857**. Booked: two fleet jobs 1074 + 1045, graph service 361, `unadmitted-run` 164.

**This does not reproduce any published number.** For the quoted m21 case (02:16:53: 704 MB published, 3786 MB physically free) there is no ledger snapshot of that second. The gap of 3082 MB is of the size of not-yet-resident (1200-2800) plus lane (1024), but the split is not measured. Missing: the waiter queue, the warden state, full grant fields (ramp, unit peak, holder) and more than the top 8 grants; `grants.json` publishes none of them.

**For m16 the arithmetic contradicts "room 0"**, so something unpublished zeroes it. Candidates (both inferred, not verified):
- warden-held subjects, which refuses everything (`H/📏️decision/🟦️.ts:874`). The 02:25-02:26 refusals of m16 show the warden at guard (pressure).
- a waiting local request of about 2 GB or more holding back `lent` (class rule, `holdsBack` in `H/🧬️schema/🔣️.json`). See section 5.

`refuseGate` alone lasts only until the next report (nominally 5 s), while m16 said "not ready" for over a minute (02:26:42 to 02:27:58 and on).

## 3. How often (measured, `runs.jsonl`, 422 refusals, 02:16:01 to 02:38:33)

| `why` as recorded | total | m07 | m10 | m16 | m18 | m21 |
|---|---|---|---|---|---|---|
| not-ready-for-gate | 268 | 79 | 15 | 59 | 0 | 115 |
| no-idle-machine (m07: `implementation-behind`) | 75 | 53 | 0 | 5 | 10 | 7 |
| memory | 44 | 12 | 0 | 12 | 1 | 19 |
| ledger | 24 | 8 | 0 | 0 | 1 | 15 |
| queue-timeout | 9 | 1 | 2 | 3 | 0 | 3 |
| replica-behind | 2 | 1 | 0 | 0 | 1 | 0 |

The `not-ready-for-gate` row split by what the 300 kept characters actually show about the pinned machine:

| | m07 | m10 | m16 | m21 |
|---|---|---|---|---|
| its own group says "not ready" | 21 | 14 | 56 | 52 |
| own reason cut off (**unknown**) | 51 | 1 | 3 | 63 |
| excluded by `cooling`/`tried`, not by need | 7 | 0 | 0 | 0 |

Cause (read): `.../FAST-LANDINGS-AND-TESTS/worker-only.ts:60` selects the machine's part with `startsWith(worker+":")`, which misses grouped lists (`g1-m16, g1-m21, ...: not ready`), falls back to the whole text and matches `/not ready for gate/` anywhere.

Of the `memory` rows, those of m16 are mostly honest physical shortage (10 "only N MB free above the floor", 2 warden, at the time of an earlier count).

## 4. Proposals

Neither lowers the floor, the lane, the warden or the class rules. With the data available I do not recommend any loosening: the machine where the ledger bites hardest (m21) is also the one at load 20 with 1024 MB of unobserved reservation, and the one with most free-looking memory that still refused (m16) has a hidden cause that must be seen first.

### P1. Say the real reason (admits exactly what it admits now)

- `B/🛰️agent/🟦️.ts:97`: drop `&&ledger.roomMegabytes>0` from `admits`. `decideRemoteExecutionNeedV1` (`B/🌡️load/🧮️need/🟦️.ts`, the `input.ledger` line) already refuses every need > 0 against room 0, with `limit` (`warden-held`, `queue-order`, `memory`, `swap-activity`, ...) and the physical figure.
- `B/🗓️scheduler/⚖️placement/🟦️.ts:52,87`: `refuseGate` should record its cause, and the sentence should say "refused a gate a moment ago: <cause>" instead of "not ready".
- Ticket script `worker-only.ts:60`: match a machine inside a comma list.
- Would have admitted: nothing more. It turns most "not ready" into a named cause within one run, which is what is needed to decide anything about m16.
- Risk for the person at the machine: none for memory. Side effect to check (read): the shortage count at `placement/🟦️.ts:214` skips `!admits` machines and would now include ledger-full ones.

### P2. Hand the cargo gate its own grant

- `B/🚀️offload/🔬️checkout-test/👷️worker/🟦️.ts:163-164`: return `reserved:true` when `cargo`, **together with** capping `--jobs` in `cargoArgumentsV1` (lines 70-74) to `floor(declared need / 1536)`. Today jobs come from the machine's free memory, not from the grant.
- Would have admitted: the inner `repo cargo` of a lent cargo gate at once, instead of queueing on its own machine; and (inferred) the test files refused while that inner request waited.
- Risk: without the jobs cap an inherited grant lets cargo run more compilers than are booked, and the over-grant stop acts only once the machine is already below its floor. With the cap the job may be slower.

## 5. Does an inner command of a lent job ask again?

Read:
- `checkoutRunEnvironmentV1` (`B/🚀️offload/🔬️checkout-test/👷️worker/🟦️.ts:65`) hands over the reservation only for `reserved` runs, which are the remote operations `cargo build`, `cargo check`, `cargo carried` (`B/🚀️offload/🛰️remote-operation/👷️worker/🟦️.ts`, `reservationOperations`). The **gate** run of kind `cargo` (same checkout-test file, lines 155-164) gets `env: environment` only. So its `repo cargo` asks the ledger again, as a local `batch` request.
- A `batch` waiter holds back `lent`. So while it waits, the machine's room for other lent jobs can be 0, and its own outer grant counts against it. (inferred consequence)
- Fallback: `hostNestedLeaseV1` lets it borrow from a grant of an ancestor process (the agent holds all fleet grants), but only on `memory`/`queue-order`, only without `exclusiveKey` (not checked for cargo), only if the largest free grant covers its least need, and **not while the warden holds** (that branch of `H/🎫️gate/🟦️.ts:525-534` skips the lease and the deadline checks).
- For ever? Not normally. After 300 s (batch) `hostAncestorDeadlockV1` throws `ancestorHolds` if it could never fit; an infeasible request starves out after 30 min; a warden hold has no deadline of its own. In all cases the action's `timeoutSeconds` ends the job. It can therefore burn the whole action budget.

Measured: nothing of the 02:10 `fleet:cargo` job was still visible in the samples from 02:27. That it waited for capacity is the reporter's observation; the path above explains how it can, but I have not seen its waiter.

## 6. Stages built (not landed, no tests or type checks run; every `.ts` parses with `bun build --no-bundle`)

`B` as above, `T` = `B/🧪️tests`, `C` = `B/🚀️offload/🔬️checkout-test`.

Stage 1 is split, because a landing reaches all machines at once and a worker renews its tools when it wants: the scheduler must know the field before any worker sends it.

### 1a, `refusal-names-its-cause-stage` (the hub's side)

Generator `refusal-names-its-cause-stage.py`. Sits on live, `after: []`. Nothing sends `withheld`; `admits` is computed as today.

| file | change |
|---|---|
| `B/🌡️load/🧮️need/🟦️.ts` | type of the causes, optional `withheld` in the report type, the sentence for it, `ungrown` in a ledger refusal |
| `B/🌡️load/🧮️need/🧬️schema/🔣️.json` | texts en/de |
| `B/🌡️load/🧮️need/🧬️schema/🏷️withheld/🔣️.json`, `B/🟦️.ts` | optional `need.withheld`, in a file of its own since 30 December: native programs embed `🌐️remote-execution.json` |
| `B/🗓️scheduler/⚖️placement/🟦️.ts` | `refuseGate(origin,cause)` keeps the cause (`gateRefused`), the sentence names it, the shortage count skips ledger room 0 |
| `B/🗓️scheduler/🟦️.ts` | passes the cause |
| `T/🧮️need-admission/🟦️.ts` | `refuseGate` takes a cause |
| `T/🏷️refusal-cause/{🔣️.json,🐍️.py,🟦️.ts}` | new: ledger room 0, sentences, shortage and headroom unchanged, a report with and without `withheld` accepted |

Restarts cache and scheduler services; renews the tools.

Overlap with pending work: `failing-worker-pauses-stage` also edits `B/🗓️scheduler/🟦️.ts`, at live lines 23-22, 96, 114, 503, 543, 664, 690, 804, 808; 1a changes only line 671. If it lands first, rerun the generator.

**Does the running scheduler of g1-server have 1a?** Run on g1-server; it only reads the list of files and digests the scheduler wrote when it started:

```
python3 -I -c 'import json,hashlib,os;R=os.path.expanduser("~/Documents/semio/");d=json.load(open(R+".cache/f/sidecars/scheduler.runtime-closure.json"));p=[k for k in d if k.endswith("🏷️withheld/🔣️.json")];print("1a loaded" if p and d[p[0]]==hashlib.sha256(open(p[0],"rb").read()).hexdigest() else "1a NOT loaded")'
```

### 1b, `workers-name-what-withholds-stage` (the workers' side, after 1a)

Generator `workers-name-what-withholds-stage.py` (run 1a's first). `after`: 1a, `held-back-counts-rounds-stage`. **Land only once the command above says `1a loaded`.**

| file | change |
|---|---|
| `B/🌡️load/🧮️need/🟦️.ts` (on 1a) | `remoteExecutionNeedWithheldV1`; the report takes `withheld` and derives `admits` |
| `B/🛰️agent/🟦️.ts` (on held-back) | `admits` without the ledger room; sends the causes |
| `B/🌡️load/📣️refusal/🟦️.ts` | `need.withheld` in the list of fields an older scheduler does not know |
| `T/🧮️need-admission/🟦️.ts` (on 1a), `T/🎟️lease/🟦️.ts` | new signature |
| `T/📮️withheld/{🔣️.json,🐍️.py,🟦️.ts}` | new: the causes, and a report with `withheld` refused by the schema as before 1a |

Why it sits on `held-back-counts-rounds-stage`: both rewrite the `admits=` expression (live line 94 of `B/🛰️agent/🟦️.ts`; that stage adds `hold===undefined`, which 1b turns into the cause `cache`). Its other hunks there (10, 25, 27, 41, 57, 67, 97, 116) do not collide in substance.

Admission is unchanged: with room 0, `need >= 512 > 0 - ungrown` always holds, so the ledger rule refuses what `admits:false` refused; the only other reader of `admits`, the shortage count, excludes room 0 (1a). Restarts cache and scheduler services; renews the tools.

### Stage 2, `inner-cargo-under-its-grant-stage` (set aside: not to be landed before the measurement below)

Generator: `inner-cargo-under-its-grant-stage.py`. `after`: `held-back-counts-rounds-stage`, `worker-fills-the-gap-stage` (pending).

| file | change |
|---|---|
| `C/👷️worker/🟦️.ts` | the cargo gate is `reserved` with `jobsPaid: rustJobsV1` (grant / 1536, 1 to 4); `checkoutRunArgumentsV1` caps `--jobs` with the grant of the task |
| `B/👷️worker/🟦️.ts` | starts the command with the capped arguments |
| `C/🧪️tests/🟦️.ts` | the cargo gate test expects `reserved` and `jobsPaid` |
| `C/🧪️tests/🎟️paid-jobs/{🔣️.json,🐍️.py,🟦️.ts}` | new vectors |

Restarts nothing; renews the tools.

**Over-grant stop (read):** it still protects the machine. It meters the task's process tree against the grant and stops it at more than 110 percent for three samples while the machine is under its floor or at critical pressure. It acts only then, not when the grant is merely exceeded. Compilers carried by the fleet or by processes outside the tree are not counted.

**Warden hold (read):** the lent lease is still refused at admission while the warden holds. Once the job runs, the inner `repo cargo` borrows its grant at once and does not wait at a hold (the inherited branch of `H/🎫️gate/🟦️.ts` returns before the wait loop; the native gate borrows likewise). The warden can still suspend or cancel its processes (`warden-cancelled`). A unit that grows beyond the grant asks the gate and can wait there.

**Open risk, check before landing (read, not run):** a lent lease books `jobs: 1`, and both gates take an inherited plan's jobs from the grant. The inner cargo will therefore probably compile ONE unit at a time whatever `--jobs` says (the native job pool may grow up to `--jobs` when cores are free; not verified). Safe for memory, but a large cargo gate could now exceed its time budget where it ran several jobs before. Run one cargo gate over several crates on a test machine and compare its duration and the `[capacity]` line.

**Measurement (run on an idle worker, before landing)**
1. Crate: `semio-framework-capacity-run-admission` (`H/🎫️gate/🚪️selection/📦️packages/🦀️rust/Cargo.toml`).
2. Compare the wall time of `repo cargo --store=isolated -- check --tests --manifest-path <that> --jobs 1` with the same command and `--jobs 4`, cold both times (the isolated store is new per run).
3. Jobs 1 at most 1.5 times jobs 4: land stage 2. Slower than that: keep it aside until a lent lease books the jobs it pays for.

### Side finding, described only

`repo fleet status` fails its `fleet` source with `$.machines[1].refusals[0].cause: value is not in enum`. Not the schema step of stage 1 and not clearly one line: `TaskResult` validates `refusal` against the same enum, so I could not find how a foreign cause got into the counts; the running scheduler or the reading binary may hold another version. Related, seen while reading: `remoteExecutionLeaseRefusalV1` (`B/🛰️agent/🎟️lease/🟦️.ts`) passes `warden-held`, `run-slots`, `growth-exceeds-host`, `light-lane`, `lane-loan` and `backfilled` through, none of which is in `Refusal`; a task result with one of them would be rejected with 400.

## 7. Tests to run

1a, new: `T/🏷️refusal-cause/🟦️.ts`. Existing: `T/🧮️need-admission` (ts and `🐍️.py --check`), `T/🧮️need-placement` (both), `T/🎟️lease`, `T/🔎️why`, `T/🧿️refusal-facts`, `T/🌐️fleet`, `B/🗓️scheduler/⚖️placement/🧪️tests`, `B/🗓️scheduler/⚖️placement/🗣️standing/🧪️tests`, `B/🗓️scheduler/🧪️tests` (all), and the type check.

1b, new: `T/📮️withheld/🟦️.ts`. Existing: `T/🏷️refusal-cause`, `T/🧮️need-admission`, `T/🎟️lease`, `T/🔎️why`, `T/🌐️fleet`, `T/🧯️rejected-report`, `T/🫧️headroom-hysteresis`, `T/🔥️cpu-headroom`, `T/🫥️publication-headroom`, `T/🏋️unit-admission`, `C/🧪️tests/🌐️scheduler`, `B/🚀️offload/🛰️remote-operation/🧪️tests/fleet-ranking.test.ts`, and the type check.

Stage 2 (when it is taken up), new: `C/🧪️tests/🎟️paid-jobs/🟦️.ts`. Existing: `C/🧪️tests/🟦️.ts`, `C/🧪️tests/⏳️queued-gate`, `C/🧪️tests/🌐️scheduler`, `T/🧰️cluster`, `T/🌐️fleet`, and the type check.

## 8. The nested grant of a test job, and stage A `inner-test-under-its-grant-stage`

`H` = `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity`, `C` = `B/🚀️offload/🔬️checkout-test`.

**Where the 2048 MB comes from (read; the match with the live output is inferred).** The inner `repo` of the job runs from a changed tree and first does the sealed tooling check (`🏛️sealed/🔁️promoter/🎟️capacity/🟦️.ts`): a quiet grant of the learned check size (303 MB, operation `command`), then, when a publication is due, a growth to the publication size. That size is `publicationMegabytes` 1536 raised by learned peaks up to `boundMegabytes` 2048 (`🏛️sealed/🔣️.json`). It is not the test file's need, so the class value 1536 and its peak 580 do not enter.

**Why it did not grow within the grant.** The gate run did not know its grant; the check borrowed from it only by process ancestry, and `upgradeHostGrantV1` ignores nesting: it asks the machine for the full size. There is one rung only, so nothing smaller is tried. The wait ends after about 300 s without progress (`SEMIO_PUBLICATION_DEFERRED`), after which a stage command goes on with the stored tools.

**Would an outer grant of 2048 MB help without the stage?** No. The code promises nothing: the growth is a machine request whatever the outer holds, and a larger outer grant books more, so it leaves less spare. (Also seen: a borrowed row that did grow would keep `nestedIn` and be counted by nobody.)

**Which ways have the fault.** The stage test, the landing's tests and the type check gate (all checkout-test gate runs), and the offloaded `repo test-file`: none of them is told its grant. Remote `cargo build`/`check` are handed the grant already. A person's own `repo test-file` has no lent grant and is not concerned.

**Class type check (question 4).** 8448 MB above the floor of 2457 needs 10905 MB available. The samples of 02:27 to 02:38 showed 2869 to 7724 MB, the fleet list at most 9180 (m12). The books would allow it (13927 - 4096 reserve = 9831); in practice no 16 GB worker takes one.

**The repair, not the mechanism of stage 2.** The job is told its grant (`SEMIO_HOST_CAPACITY_WITHIN`), and the ledger lends everything from inside it out of that grant.

| file | change |
|---|---|
| `H/🪆️within/{🟦️.ts,🔣️.json}` | new: the rule, the marker line, texts en/de |
| `H/🎫️gate/🟦️.ts` | a request from inside a job is lent from its grant or refused at once (`nestedExceedsGrant`, both figures); a quiet grant grows inside it, else the refusal is left in its upgrade request |
| `H/🔼️upgrade/🟦️.ts` | the asker reads that refusal and throws it |
| `C/👷️worker/🟦️.ts` | test, type check and `test-file` runs are `within` |
| `B/👷️worker/🟦️.ts` | a run that failed and said it outgrew ITS grant is answered `refused: memory` with held and needed, never a red test |
| `H/🪆️within/🧪️tests/{🔣️.json,🐍️.py,🟦️.ts}` | vectors: the measured case, a person's machine without the variable, growth within 2048 and refused within 1536 |

On live, `after: []`. Only overlap with pending work: the import line 7 of `H/🔼️upgrade/🟦️.ts` with `ledger-ignores-unknown-fields-stage`; rerun the generator if that lands first. Restarts cache and scheduler services; renews the tools. The inner command runs the worker's stored tools, so the rule acts on a worker only after it renewed them.

**What the caller does with the "no" (inferred, not run).**
- Tooling publication in a stage run: it fails at once, the stage fallback serves the stored tools and the test runs. Green stays green. A failed run that carries the marker becomes `refused: memory` (needed MB).
- The scheduler does not raise the need by itself: the hub must send the job again with `needMegabytes` of at least the reported figure. 2048 lets the publication grow inside the grant without any wait.
- The over-grant stop is unchanged.
- New: a test whose inner command needs more than the job holds is refused where it used to wait for spare machine memory (a cargo-routed test file in a 1536 MB job, for example).
- Not covered: a warden hold still makes the inner request wait; the native (Rust) gate has no twin of the rule.

**Found for stage 2 (read):** a lent grant's carried plan has `fixedMegabytes` = the grant and `memoryMegabytes` 0, and the native borrow refuses that for a retained grant (`H/🎫️gate/📜️receipt/🤝️borrow/🦀️.rs`, `resolve_plan`). Stage 2 as built hands over exactly that plan; rewrite it before landing.

**Tests to run for stage A.** New: `H/🪆️within/🧪️tests/🟦️.ts`. Existing: `H/🧪️tests/🪆️nested-lease`, `H/🧪️tests/🪢️ancestors`, `H/🧪️tests/zz-parent-grant.test.ts`, `H/🧪️tests/🌱️upgrade-grow`, `H/🧪️tests/👥️upgrade-agents`, `H/🧪️tests/🌱️grow.test.ts`, `🏛️sealed/🔁️promoter/🎟️capacity/🧪️tests`, `C/🧪️tests/🟦️.ts`, `C/🧪️tests/🌐️scheduler`, `T/🌐️fleet`, `T/🧰️cluster`, and the type check.

## 9. `test-jobs-start-no-publication-stage`

Generator `test-jobs-start-no-publication-stage.py`; on live, `after: []`. Restarts the cache service; renews the tools. Stage A now sits after it (`after`, same `C/👷️worker/🟦️.ts`; its generator was adapted).

The modes of `🏛️sealed/🔣️.json` are only `sealed` and `promote`; neither means "stored". A third mode value would make an older trampoline refuse to start, so the stage adds a variable that old code ignores: `SEMIO_REPO_STORED_ROOT`, set to the folder the job runs in (tests, type check, `test-file`; not the cargo gate). The trampoline honours it only for that very root, in sealed mode, and only when the door and every needed kernel are stored.

| file | change |
|---|---|
| `🏛️sealed/🔣️.json`, `🏛️sealed/🧬️schema/🔣️.json` | `promotion.stored.environment` |
| `🏛️sealed/🟦️.ts` | `sealedStoredJobV1` |
| `🏛️sealed/🚦️trampoline/🟦️.ts` | such a start counts as stored-only |
| `C/👷️worker/🟦️.ts` | sets the variable in the job's environment |
| `🏛️sealed/🧪️tests/🗃️stored-job/`, `C/🧪️tests/🗃️stored-job/`, `C/🧪️tests/🟦️.ts` | vectors, oracles, one trampoline test and one job-environment test |

**1. Which tools run (read).** The overlay links `.🧬semio`, so the job reads the worker's own store. Today's fallback runs the stored pointers; the new way runs the same pointers, so the same bytes. The difference: today, when the publication succeeds (memory was free), the job runs the overlay's tools instead, and (inferred, not seen) that publication moves the worker's own pointer to code that is not landed. Both end.
**A stage that changes the test runner** (`🔬️test-file` is part of the tool closure): today the staged runner runs if the publication succeeds, else the stored one; then always the stored one. The test files and the code they import come from the overlay in both. So the gate no longer exercises a change of the runner or of other tool code: check such stages on their own (`landing-renews-tools.py` names them).

**2. No or old stored tools (read).** With any needed entry missing, the variable does nothing and the start publishes as today. `implementation-behind`, and waiting for the worker to reach the current cut, are decided by the checkout-test worker before the command starts; unchanged. A job no longer renews the tools as a side effect; the worker's ready stages still do.

**3. Background publication (read).** For such a start: none (no promotion, no detached refresh, no group refresh), in it and in the commands it starts for the same root. The worker's own renewal and resident services are untouched.

**4. Tests of sealing (read).** The variable reaches the test program, but names the job's folder, and the sealing tests work on their own fixture roots (`makeFixtureWorkspaceV1` in `🏛️sealed/📤️promotion/🧪️tests/exact-source.test.ts`, `🏛️sealed/🧪️tests/🧺️shared-generation`, `🗂️store`) or pass an explicit environment. `🚪️door/🧪️tests` start `status` and `tools exec --light` on their own root, which run stored anyway. I found no test whose result changes; a new vector holds the case.

**What this changes for stage A.** The publication no longer happens in a test job, so A no longer meets it; A stays the rule for every other command inside a job.

**Tests to run.** New: `🏛️sealed/🧪️tests/🗃️stored-job/🟦️.ts`, `C/🧪️tests/🟦️.ts`. Existing: `🏛️sealed/🧪️tests` (store, shared-generation, host-seal and the policy schema tests), `🏛️sealed/📤️promotion/🧪️tests`, `🚪️door/🧪️tests`, `C/🧪️tests/🌐️scheduler`, and the type check.

### 9.1 The cargo gate: `cargo-jobs-publish-nothing-stage` (after section 9, 4 files, renews the tools, restarts nothing)

Does the inner `repo cargo` of a gate job reach the sealed publication? **No** (read, not run). Cargo is answered natively (`B/⌨️command/🦀️cargo/🦀️.rs:34`; the TS side refuses it, `B/⌨️command/⚙️runtime/🟦️.ts:54`). The TS it starts (`🛰️fleet-grant/🦀️.rs:20`, the unit-cache entry, generated-source scripts) runs directly, not through `B/🚪️door/📜️script.ts:35`, the only start of `startImplementationV1` I found. A generator that itself ran `repo run` would reach it.

The stage still names the stored tools for a cargo gate (second line of defence for such a nested start). What the cargo path does reach: a checkout whose Cargo contract is newer than the installed binary starts a background reinstall of the machine's `repo` (`reinstall::heal`, `🦀️cargo/🦀️.rs`), from a gate job out of the overlay, so from code that is not landed. The stage sets `SEMIO_REPO_SELF_REINSTALL=off` for every gate job; the job then ends with the stale-binary refusal (how the requester words that refusal: not checked). `rustGroupOfManifestsV1` runs in the agent from the worker's checkout and only reads the overlay's manifests; the compiler wrapper is the installed binary.

## 10. `type-check-books-its-peak-stage`

Generator `type-check-books-its-peak-stage.py`; `after`: `inner-test-under-its-grant-stage`, `test-jobs-start-no-publication-stage`. Restarts cache and scheduler services; renews the tools.

**The key today** is not the first file: `checkoutTestPeakKeyV1` keys every type check as `typecheck`, so one large check sizes all. Now it is `typecheck_0|1|2` by the number of named files (up to 40, up to 120, more).

**Size rule** (first booking, until a peak of that size was measured; then peak x 1.15): 3072 MB up to 40 files, 5632 MB up to 120, else 8448 MB (no data above 94 files; in practice the hub).

| files (`changed` of the logs) | measured MB | first booking MB |
|---|---|---|
| 5 | 851, 1161, 2008 | 3072 |
| 6 | 2213 | 3072 |
| 8, 13, 16 | 853, 841, 1356, 909 | 3072 |
| 14, 26, 27, 34 | 2447, 2404, 2443, 2368 | 3072 |
| 87 | 4408 | 5632 |
| 94 | 3200 | 5632 |

The file counts of 1161 and 851 MB are assumed (small). The `changed` figure of the logs may not be exactly the number of files a gate names. The number of importers is not known when the booking is made and is not used.

**What stops a check at its booking.** Nothing does today: the worker's over-grant stop acts only once the machine is below its floor, and the compiler runs under Bun, which ignores the heap limit that is set (`🧠️heap/🟦️.ts`). The stage runs the compiler of a job under `node`, with `--max-old-space-size` = booking - 768 MB. V8 then ends the process at that limit whatever the machine has free, and the job was admitted only with room for the whole booking, so this is before the floor. Limits: the 768 MB for the orchestrator and the compiler's non-heap memory are an assumption, not measured; with no `node` on the path the run is answered "needs more" and not compiled. A person's own `repo typecheck` is unchanged.

**Nested grant (rule A).** The inner `repo typecheck` asks for a compiler grant of its own (8448 MB when nothing was measured). Inside a job it now takes the grant of the job (`SEMIO_HOST_CAPACITY_WITHIN` of stage A) and learns nothing from the capped run.

**One repeat.** A compiler that hits its limit writes the marker of stage A with the next rung; the worker answers `refused: memory` with `[needs N MB after <machine>]`; the scheduler declines it at once instead of trying others with the same booking; the client records N, repeats once with N on another machine, and then gives up as `no-compatible-worker`, which the land gate does not retry (the check runs on the hub or here). A pinned worker (`--worker`) is not repeated. It is never reported as a type error.

| file | change |
|---|---|
| `🔬️typecheck/🔣️.json`, `🧬️schema/🔣️.json` | ladder, size limits, overhead |
| `🔬️typecheck/🛂️capacity/🟦️.ts` | inside a job: the job's grant, heap inside it, the marker |
| `🔬️typecheck/🟦️.ts` | compiler under `node` inside a job; exit 134 counts as a crash |
| `C/📐️policy/🟦️.ts`, `C/🔌️client/🟦️.ts` | key by size, first booking, one repeat |
| `B/🗓️scheduler/🟦️.ts`, `B/👷️worker/🟦️.ts` | no requeue for "needs more"; the message names it |
| `🔬️typecheck/🧪️tests/📏️booked-by-size/` | vectors (the table), oracle, the heap limit with a real `node`, the job's grant and marker |

Overlap with pending work: `typecheck-native-stage` edits the same lines of `🛂️capacity/🟦️.ts` and `🔣️.json` of the type check; rerun or rebase whichever lands second. `test-jobs-start-no-publication-stage` touches one line of `🏛️sealed/🟦️.ts` next to `hub-publishes-by-the-clock-stage`.

**Not covered by a test:** the client's single repeat and the scheduler's "no requeue" (both need a fake fleet); run one deliberately small booking against a worker.

**Tests to run.** New: `🔬️typecheck/🧪️tests/📏️booked-by-size/🟦️.ts`. Existing: `🔬️typecheck/🧪️tests` (all), `🔬️typecheck/🛂️capacity/🧪️tests`, `🔬️typecheck/⚙️compiler/🧪️tests`, `C/🧪️tests` (all), `B/🗓️scheduler/🧪️tests`, `B/🚀️offload/🛰️remote-operation/🧪️tests/📏️measured`, the land remote tests, and the type check.

## 11. What else a job's copy can write into the worker's checkout (reading only)

`L` = `🏗️build/🚉️land`.

### 11.1 Links and copies (read: `L/🪟️overlay/🟦️.ts`, `L/🔣️.json` `overlay`)

| folder | in a `w-…` overlay | decided by |
|---|---|---|
| `🧰️framework`, `🌎️hub`, `.storybook`, every top folder with a staged path | cloned (private) | `roots` plus the first segment of each staged path |
| root files | cloned | `rootFiles: *` |
| `.🧬semio` | **linked whole** | listed in `links`; cloned only if the stage has a path under it (then the whole folder, caches included) |
| `.nx` | linked whole | same rule |
| `.cache` | real folders to depth 3, **every file and every deeper folder linked** (`image.json`, `fixed.dir` copied; `f/identity`, `f/runs` withheld, public trust files copied) | `mirrors: {".cache": 3}` |
| `✏️s` | linked whole unless staged or the stage has Rust; then members cloned, heavy ones linked | `rustRoots`, `heavyMembers` |
| `node_modules` | real folder of links into the live generation; workspace packages relinked to the copy | `landBindDependenciesV1` |

Through `.cache`: writing a new file, or replacing one by rename in the top three levels, stays private; appending or writing in place follows the link; anything inside a fourth-level folder is live.
The link rules are not the main path: a gate job also gets `SEMIO_MACHINE_STATE_DIRECTORY=<live checkout>/.cache` with `SEMIO_WORKSPACE_ROOT=<copy>`, so every `machinePathV1` writer in it uses the live `.cache` directly. A `test-file` job without an overlay runs in the live checkout itself (it runs landed code).

### 11.2 and 11.3 What is reachable, by harm

| # | what | writer | kind | can unlanded code make others read wrong? |
|---|---|---|---|---|
| 1 | `.🧬semio/🦑️repo/{🎫️tickets,🎯️goals,🚧️blockers,📊️metrics (not coverage),💡️ideas,💬️prompts,✍️notes,🧑️‍💻️devs,📋️config.toml}`, `.🧬semio/🦅repo/🎫️tickets` | anything that resolves them from the workspace root | **state, replicated to every machine** | yes by path. I found no test that writes there (coverage under `📊️metrics` is git-ignored); not an exhaustive search |
| 2 | `.🧬semio/🦑️repo/⚡️cache/implementation` (pointers, `partition.sqlite`, `checked`/`blocked`) | the inner `repo` | **state**: the worker's own tools | yes. Section 9 closes test and type check jobs; **a cargo gate: see 9.1** |
| 3 | `.cache/f`: `state.wal`, `state.ckp`, `cursor.json`, `claims`, `quarantine*`, `release*.json(l)`, `unpublished-edits.jsonl`, `refused-paths`, `health`, `mirror-state` | replica code | **state of the replica** | yes if a test drives replica code against the job's root; replica tests use their own temporary roots as far as I know (not checked one by one) |
| 4 | `.cache/f/sidecars` and resident services a job starts | graph, cache, scheduler services | **state**: which process serves this machine | yes: a service started from the copy would register as the machine's and serve unlanded code, and the copy vanishes afterwards (inferred, not seen) |
| 5 | `.cache/f` memos: `gate-peaks*`, `offload-test`, counters, `key-samples`, `graph-state*`, `closure-graph`; `.nx/workspace-data` | build tooling | state that only sizes or skips work | wrong sizes, a stale graph; no wrong source |
| 6 | `.cache/f/provision-leases`, `owner-claims`, `ready` | tooling | leases | a killed job can leave a lease; no wrong content |
| 7 | compiler and unit caches, `.cache/b/d` dependency generations (also through `node_modules`), tool downloads | cargo, tsc, bun | by content | harmless, except that writing INTO a package folder of a generation changes it for everybody |

Outside the checkout and untouched by this: the capacity ledger and the type check cache under `~/Library/Caches`.

### 11.4 The smallest right change

1. **Clone instead of link** (APFS copy-on-write is nearly free): `.🧬semio/🦑️repo/⚡️cache/implementation` (stored tools, private pointers), `.cache/f/graph-state`, `closure-graph`, `.nx`. Do not provide the rest of `.🧬semio` at all, except `⚡️cache/tools`.
2. **Private machine state**: point `SEMIO_MACHINE_STATE_DIRECTORY` at the copy's `.cache`, with `machine.json` and the public trust files copied.
3. **Keep shared** (speed): dependency generations (`.cache/b/d`), compiler and unit caches, tool downloads, `provision-leases` (otherwise two installs can race).
4. **Enforce it**: run the job under the darwin sandbox the worker already uses for compiler actions, denying writes below the live checkout except the folders of point 3. Links cannot be made read-only one by one, and only this also stops absolute paths.

What breaks: a job would no longer reach the machine's running graph service, so it starts its own (memory, and it must end with the job) or the service socket has to be allowed explicitly; peaks and counters written inside the job are lost (the requester still gets the peak in the answer); any test that relies on tickets or other `.🧬semio` content of the real checkout fails; a stage that stages a path under `.🧬semio` still needs that file in the copy. None of this is measured; try it on one worker first.

### 11.5 g1-m08: why the served state changed without a renewal

The number is the digest of a partition group: entry, snapshot digest and loader of the door and its kernels (`partitionGroupDigestV1`). "Previous" answers the first usable stored group that has the needed kernels, ordered by the door's `promotedAtMs` over current and earlier groups (`partitionStoredV1`, `🪢️pinned/🟦️.ts`). So it changes without a job's publication when:
- **a single entry is renewed** by any start and the resulting set is coherent: the group is committed by the next start (`acquirePartitionGroupV1`), although another kernel keeps failing to bundle;
- a capture takes **last proven bytes** for a broken file (`📤️promotion/🛟️last-proven`), which gives that entry a new digest;
- the **order** changes: a door refreshed with the same digest gets a newer `promotedAtMs`; groups with the same door but another kernel set tie and come in database order;
- a group **drops out**: collection, a pin that fails, quarantine; a worker restart forgets which groups failed to pin.

Measured: `serving.json` of g1-m08 says `previous`, state `d7790b51159c`, behind 22849 s, "the bundle failed, at `🗣️standing/🟦️.ts:5`". Read: the above. Which of them happened cannot be told from the hub; on m08, the `groups` table of `partition.sqlite` with each door's `promotedAtMs`, and `capturedAtMs` of the receipts, would settle it. Inferred: a job's publication is unlikely there, because m08 was drained at the hub.

## 12. The private copy (design, reading only)

### 12.1 Piece one: a private, nearly empty `.🧬semio` in every overlay

Aim: nothing a job writes by a path below its copy reaches tickets, goals, blockers or config. Absolute paths into the live checkout stay open until the sandbox.

**The copy holds**
- `.🧬semio/` and `.🧬semio/🦑️repo/`: real folders. `.🧬semio` must exist (root search looks for it).
- `.🧬semio/🦑️repo/⚡️cache`: one link (junction on Windows) to the live folder, as today: stored tools and tool downloads stay readable. Git-ignored, not replicated.
- `.🧬semio/🦑️repo/📋️config.toml`: copy.
- The test inputs below: copies. Nothing else. A stage's own paths below `.🧬semio` are written on top like any staged file; the folder is never cloned whole again.

**Files to change** (`L` = `B/🚉️land`)
1. `L/🔣️.json` `overlay`: drop `.🧬semio` from `links`; add `"private":[{"folder":".🧬semio","links":["🦑️repo/⚡️cache"],"copies":["🦑️repo/📋️config.toml", ...list below]}]`; the same in `L/🧬️schema`.
2. `L/🪟️overlay/🟦️.ts`: take `private[].folder` out of `top` in `landBuildOverlayV1` (else a staged path below clones every ticket, 9 GB on the hub); where the links are made (about line 491) make the folders, `landSymlinkV1` the links, `landCopyInputsV1` the copies. A warm overlay already removes the old link (it is not in `kept`; removing a link does not follow it).
3. `L/🎭️stage-run/🟦️.ts:105`: `stageLandPolicyV1` also drops private folders that are in `realFolders` (the stage mirrors those itself).
4. Vectors and oracle: an overlay of a fixture checkout with a ticket, a goal and a listed input; after writes through the copy the fixture is unchanged, the input reads, `⚡️cache` resolves to live. Plus a law test: every literal path to an existing ticket file in a test file is in the list.

Cost: today 0 s (one link). Then a few folders and 48 files, about 1 MB, under a second (estimate, not measured on a worker).

**Who needs `.🧬semio` today** (searched: files in test folders of `🧰️framework`, `✏️s`, `🌎️hub` naming it literally, 453, of them 179 JSON vectors; a path built from parts can be missed). They get it through the whole-folder link, relative to the test file or to the working directory.
- 43 test files write below a ticket's `🗑️generated`: works in the private folder, and the output goes with the overlay. One that expects an existing parent and does not create it would fail (not checked one by one).
- 21 test files read an existing ticket file or folder; paths below `🎫️tickets/🎆️26/`:

```
🌙️05/☀️15/BOARD-REACT-RECONCILER: _tmp/package.json
🌙️06/☀️06/INFINITE-WORLD-2D-REFERENCES: 2d_references_on_grid_ff798114.plan.md
🌙️08/☀️06/OS-EXCLUSIVE-STATE-AUTHORITY: 🧪m3-plugin-component.pre-patch.rs
🌙️08/☀️11/CLEAN-ARCHITECTURE-LAYERING-ENFORCEMENT: 📓️w2-schema-api.md
🌙️08/☀️12/SEMANTIC-MUTATIONS-DIRECT-LEAF-OVERHAUL: 📓️taxonomy.md
🌙️08/☀️16/FULL-STDIO-ARTIFACT-STANDARDS-CODECS-INFERENCES-AND-MUTATIONS: Cargo.toml, derive-dwg-fixture.c, generate_w1_a_gltf_create_scene.mjs, 📓️w1-gltf-create-scene-frozen-audit.md
🌙️08/☀️17/END-TO-END-TAXONOMY-NORMALIZATION: 📓️goal-session-status.md
🌙️08/☀️17/MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME: terra-number-deasync.py, 🎫️ticket.json, 📌️important.md
🌙️08/☀️27/SUBSET-SCOPED-EXTERNAL-ORACLE-MUTATION-TESTING: 📓️pdf-fixtures-are-not-admissible-evidence.md
🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END: 📓️w6-epjson-io.md
🌙️09/☀️08/SCOPE-OWNED-SCHEMA-CONTRACTS: 📋️execution-contract.md, 📓️wp4b-mutations.md
🌙️09/☀️22/WFC-PRODUCTION-READY-END-TO-END: scheduled-grant-need-oracle.py
🌙️10/☀️14/ABSTRACT-REPO-BUILD-TOOLS-AND-ADD-BAZEL: asset-publication/🧬️schema.json, tooling-diagnostic/📜️script.ts, tooling-diagnostic/🔣️schema.json, graph-purpose/, parent-factory/
🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION: wave-1122-dist/proof/
🌙️11/☀️23/ARCHITECTURE-COURSE-REDEPLOY-READINESS: 📐️design-spec.md
```

A `test-file` job without an overlay runs in the live checkout and is not covered (landed code).

### 12.2 Piece two: the replica state in `.cache/f` cannot be written

State meant: `state.wal*`, `state.ckp*`, `cursor.json`, `claims/`, `quarantine/`, `quarantine.jsonl`, `release*.json(l)`, `unpublished-edits.jsonl`, `refused-paths.json`, `mirror-state.json`, `tree-epoch.json`, `replica-*.json`, `health.json`, `held-*`, `lost/`, `conflicts*`, `identity/`.

What a job reads there (by literal name in library and process code, not a proof): `machine.json` (many readers), `tree-epoch.json` (graph), `quarantine.jsonl` (cargo's "profile changed" message), public pins and `registration.json`, `claims/` (`repo claims`), the age of `state.wal` (graph sidecar only). No job-side reader of `state.ckp` or `cursor.json` found. Writers a job does need: `runs/`, `tmp/`, counters.

| machine | prevention | without it |
|---|---|---|
| macOS | `sandbox-exec`: `allow default`, `deny file-write*` on the real paths of the list | private machine state |
| Linux | `bwrap`: everything bound, `--ro-bind` `.cache/f`, `--bind` the writer folders over it (a bound folder, not single files: the daemon replaces them by rename). Whether workers have a working `bwrap`: not checked | private machine state |
| Windows | none (only `isolated-root`) | private machine state |

"Private machine state": do not tell the job to use the live folder; point `SEMIO_MACHINE_STATE_DIRECTORY` at the copy's `.cache` holding copies of `machine.json`, `tree-epoch.json` and the public trust files. It stops every writer that resolves through `machinePathV1`, not an absolute path or replica code given the live root. It is the only protection on Windows.

The macOS lock must go with the kernel guard (`⚡️caching/💾️storage/🔒️enforcement/📦️budget/🚧️fence/🧯️machine-commands`): a confined process cannot apply another sandbox. So the job profile carries the guard's own denial (`/bin/launchctl`, with `ps` let out), which the guard then finds in force; and a run with a file of `kernel.sandboxed` (8 test files) or an active exception test runs without the job lock.

### 12.3 After these two, a line each
- Lock the whole live checkout (only writer folders open): same mechanism, after piece two has run on one worker.
- Running graph service: keep its socket reachable; a service a job would start must not register for the machine.
- Peaks: the requester gets the job's peak in the answer; keep `gate-peaks` writable or let the agent record it.
- Stored tools: clone `⚡️cache/implementation` instead of linking (3.1 GB on the hub, APFS clone; seconds not measured, Windows would copy).
- `.nx` (39 MB), `.cache/f/graph-state` (60 MB), `closure-graph` (22 MB): clone (hub sizes; seconds not measured).
- Section 11 row 2 is answered in 9.1.

## 13. `job-copy-has-its-own-semio-stage` (built from 12.1; `.ts` parses, nothing run)

15 files, renews the tools, restarts `cache`, `after: []` (test-jobs has landed; no file shared with the cargo stage).

**Correction to 12.1.** The list has 26 rows, not 48 files: 12.1 also counted paths that only appear in `@see` comments, and it missed files read through a ticket-folder variable.

- The list is its own file, `L/🪟️overlay/🎫️ticket-reads/🔣️.json`; every row says in English and German where its text belongs. A staged list is the list of its own overlay.
- **What a stage brings is checked, not the whole tree.** The `dangling-imports` gate of the land check reads only the staged test files; one that names a ticket file which is there and not listed is refused, in English and German: move the text beside the test, or add a row. No new gate id. It does not see a path built from parts.
- The test beside the list holds that rule on vectors, and for every row: the path is there and the files the row names (`readers`) still name the ticket and the file.
- The full search is a script of this ticket, `full-ticket-read-search.py`, not a test.
- Policy: `overlay.private` replaces the `.🧬semio` link: `⚡️cache` linked; `🎫️tickets`, `🎯️goals`, `🚧️blockers` empty folders; `📋️config.toml` copied.

**The hub's overlays** (read)
- `stage test`: nothing changes. It mirrors `.🧬semio` itself (`stageLandPolicyV1` drops the private rule), and it already leaves `🎫️tickets` empty with the named files copied in (`🏗️build/🫥️omitted`). So a test writing a ticket's `🗑️generated` there was already private.
- Land check (`landRefreshedBuildV1`): it linked `.🧬semio` whole. A test writing a ticket's `🗑️generated` during a land check wrote into the live checkout; now it writes into the copy.
- A retained overlay from before: the warm build unlinks the old link (`.🧬semio` is not among the kept folders) and builds the folder. No full rebuild. An overlay that had cloned `.🧬semio` because a stage wrote below it loses that clone once (a slow removal).

**Still open, the next piece:** `⚡️cache` is a link, so a job can still write into the tool store. It is named in the docstring of `landPrivateFoldersV1`, and one vector row (`reaches: true`) flips when it is closed.

**Never follows a link.** Test `L/🪟️overlay/🧪️tests/🔒️private`: cold, warm, warm, then removal of the overlay, and an old `junction` to the live folder on a warm and a cold build; the live tree is compared byte for byte. `junction` is a real junction on Windows and a symbolic link elsewhere, so each system proves itself only where the test runs. A policy that still lists `.🧬semio` among `links` is ignored for it: otherwise building the private folder would write through the link into the live tree.

**`repo` commands inside a job** (read, not run)
| command | now |
|---|---|
| finding the root, reading the config | same |
| ticket list or show | only the listed files; no ticket |
| ticket open, blocker report | written into the copy, gone with it |
| close or reopen a ticket or goal | not found |
| devs, metrics, notes, prompts | absent |

**Landing order.** `overlay-refresh-by-change-stage` edits the same overlay file; the generator applies to both forms: rerun it after that stage lands. `empty-runs-are-red-stage` shares `stage-run/🟦️.ts`; the anchors still match on it.

**Tests to run:** `L/🪟️overlay/🧪️tests/🔒️private/🟦️.ts`, `L/🪟️overlay/🎫️ticket-reads/🧪️tests/🟦️.ts`, `L/🔬️gates/🧪️tests/🟦️.ts`, `L/🪟️overlay/🧭️program/🧪️tests/🟦️.ts`, `L/🎭️stage-run/🧪️tests/📌️workspace-imports/🟦️.ts`. The two Python oracles of the stage agree with their vectors (run on the staged files; the TypeScript tests did not run).

**Order in a warm build, and the old link** (read). (1) The refresh sets aside real folders only; a link is not a directory entry to it. (2) The removal of what is not kept unlinks `.🧬semio`. (3) Top roots are brought up to date, then the links: `landWithholdV1` removes only below `.cache`, and the manifest and input steps skip what exists. (4) The private folder, then the staged writes and deletes. Nothing writes below `overlay/.🧬semio` before (2). The private folder unlinks a link again itself, but late, so the test now pins the order: at the first filled root the old link must be gone, with a staged write and delete below `.🧬semio` and the live tree byte for byte.

**Disposing of a worker's copy:** the same guarantee as today. It is the same recursive removal; it unlinks a link at any depth and never descends, and today's copy already holds links that deep (the `.cache` mirror). The test removes a copy with `⚡️cache` linked and compares the live tree.

## 14. A gate job published into the machine's store: `test-copies-never-publish-stage`

**Cause (read, not run).** The first stored-job stage (mine, section 9) never took effect in an overlay. A stored snapshot names the folder it was captured from (`{"version":1,"root":"/Users/…/semio",…`, seen in the hub's store). `readSealedPointerV1` treats a snapshot of another folder as foreign (`sealedSnapshotInNamespaceV1`), and an overlay is another folder. So in a job every pointer read as missing: `storedOnly` was false whatever the variable said, and "no pointer" means "promote", in **any** mode, for every kernel (`test-file` pins them all). The test of section 9 published and started in one and the same folder, so it could not see this.

- `SEMIO_REPO_SEAL=promote` in the job: not needed for this, and unlikely (inferred): the worker sets it for its promotion child only, and the door sets `sealed` for what it runs. How the agent inherits its environment on a restart: not established.
- Not explained: why m10's job published nothing, and m21 is clean. The mid-renewal start of m16's agent is not needed by this cause. The job records and `events.jsonl` of those machines would tell whether their jobs reached the TypeScript door at all.
- The other fingerprint of the door entry: the folder path is part of the snapshot text, so the same files in another folder give another digest.

**The stage** (16 files, directly on live, holds all of `cargo-jobs-publish-nothing-stage`; do not hand that one over).
1. Job environment (`sealedStoredJobEnvironmentV1`): every job, the plain `test-file` too, inherits no variable that asks for a publication or a reinstall.
2. Trampoline: a process whose root is named, or is a copy whose store lies outside it, goes to its own start (`startStoredV1`) before any mode is read. It reads the pointers as the store's owner, pins a group without committing it, runs the stored door on the copy, else ends 75 with `[implementation:not-verified]`; the worker then fails the run as its own fault (that the hub reads this as "elsewhere" is inferred).
3. `resolveSealedImplementationV1`, `commitStagedSealedV1` and the group commit refuse in such a copy, no variable needed.

**"Each enough by itself" is not true for 1**: the cause works in every mode, so only 2 and 3 are locks. 1 runs in the agent's own code; 2 and 3 run from the copy's text, so a stage that changes those files can undo them.

| way from a copy into the real store | closed by |
|---|---|
| pointer, snapshot, receipt, loader, `blocked.json`, held rows (last proven), events, load verdicts, contents, collection after promotion | 2, 3 |
| partition group made current | 2, 3 |
| `checked.json`, background claim, withdrawing a pointer, retiring entries, `verifications.jsonl` | 2 only |
| quarantine of a failing door (by the stored door) | **open** |
| `repo cache gc` in a job collecting the store | **open** |
| a test writing the files itself | **open** (12.2) |
| reader pins, verification memos | open by design |

**Also changes:** an overlay on the hub with a linked store (land check) now runs stored tools too, instead of publishing into the hub's store.

**Risk, run first:** the stored door working on an overlay has never run. If it cannot, every gate job ends "not verified" (closed, not dangerous). Try one gate job on one worker. A stage that adds a kernel cannot be tested on a worker until the kernel is published.

**Takes effect:** 2 with the landed text; 3 with the renewed tools; 1 when an agent has restarted **after** its renewal.

**Tests:** red on live's text: `🏛️sealed/🧪️tests/🚫️copy-publication/🟦️.ts`. Then `…/🚫️copy-publication/🧼️job/🟦️.ts`, `🏛️sealed/🧪️tests/🗃️stored-job/🟦️.ts`, `🔬️checkout-test/🧪️tests/🟦️.ts`, and the sealed trampoline and promotion tests. The three Python oracles agree with their vectors.

## 15. The lock outside the copy (three stages built; `.ts` parses, oracles agree, no test or type check run)

### 15.1 Sandbox or a store of its own

| | (a) sandbox around the job | (b) a store of the copy's own |
|---|---|---|
| stops a publication through a path of the copy | yes | yes |
| stops an absolute path into the real store | **yes** | **no** |
| `repo cache gc` in a job, setting aside a failing tool | closed | closed (they act on the copy's store) |
| the stored start (reader pin, verification memos) | **breaks**: it writes the real database, so it needs a store of its own anyway | writes its own |
| the 8 test files with their own sandbox | cannot run under it, so those runs stay unlocked | no change |
| Linux | needs a working `bwrap` (not checked) | same as macOS, copy instead of clone |
| Windows | **nothing** | holds |

**Chosen: (b) now.** It works on every system, and (a) cannot be had without it. With (b) live, (a) is a short next stage on macOS and Linux: deny the whole real store by its real path, since no job writes it any more. It is not built: nothing here has run a whole job tree under that profile, and a wrong profile gives false red verdicts. So **"cannot write" is not yet true**: a path written out in full still reaches the store, on every system.

Seeded: per entry the current pointer, the snapshots of the current and every grouped digest with receipt and loader, `contents/` (105 MB on the hub) and `partition.sqlite`; about 170 MB of the 3.1 GB (the rest is history and snapshot lanes). Clone on APFS, copy elsewhere; seconds per job not measured.

`job-has-its-own-tool-store-stage` (9 files, after `test-copies-never-publish-stage`, renews the tools, restarts `cache`; holds only once the agent has restarted after its renewal): `L/🪟️overlay/🧰️tool-store`, called by `L/👷️remote-worker` (installed text); the stored start reads the seeded store with the named source (`seeded.json`); a seeded store counts as "stored tools only" without any variable.

**One state, never a torn one.** The group database is taken with `VACUUM INTO` from a read-only connection, not copied. Probe on the hub with Python's SQLite 3.54 in the scratchpad (not Bun's library): the copy passes `integrity_check`, also while a writer holds the database; opening read-only may leave an empty `-wal` and a `-shm` beside the real file, its content stays. No consistent copy: no pointer is seeded and the stored start says "not verified". Each `current.json` is read once, that text is written, and only after its snapshot, receipt and loader are in the copy; else the entry is left out. `contents/` is cloned while others may write; a failing clone refuses the job.

**Tests.** `…/🧰️tool-store/🧪️tests/🚫️unlocked-job`: the job is begun by the worker's own `createCheckoutTestsV1` with `landWorkerOverlayV1`; its copy runs a publisher without locks, the real collection, and a setting aside, one case each; the real store byte for byte (without empty `-wal` and `-shm`). It imports only what live and the first stage have, so it is red there by behaviour (read, not run). `…/🗃️consistent`: a writer that writes and checkpoints without a pause; a gone snapshot; a broken database.

### 15.3 `job-is-denied-the-real-store-stage` (**not to be handed over** before the trial; 6 files, after the own store)

The worker wraps the job's command: `sandbox-exec` with the kernel guard's profile plus `deny file-write*` below the real path of the store; `bwrap --dev-bind / / --ro-bind <store> <store>` on Linux. Nothing else changes. **Windows, and Linux without `bwrap`: no lock; only the own store holds.** A gate that names a test file of `kernel.sandboxed` or of an active exception runs unwrapped; the two tests of this work join that list, because they start a sandbox.

**The trial, on one Mac and one Linux worker, must show:**
1. A test gate, a type check and a cargo gate end as they do without the wrapper, on the same stage (same verdict, about the same seconds).
2. Inside a job, writing a file below the real store by its full path fails; writing below the copy works.
3. Nothing inside a job tries a second sandbox: compiler actions, the remote-execution sandbox and any tool that calls `sandbox-exec`. Search the job output for "sandbox_apply".
4. The kernel guard reports the test process confined, not "missing".
5. A gate with one of the sandboxed test files passes (unwrapped).
6. Memory peaks and cancellation still reach the job's processes through the wrapper.
7. Linux: `bwrap` is installed and works without privileges; a job's services end with it.

### 15.2 `start-code-stays-on-the-hub-stage` (12 files, `after: []`, land first)

- The list: `🌐️remote-execution/🚀️offload/🔬️checkout-test/🚫️start-code/🔣️.json` (folders, locks with their symbol, the line in English and German). Tests and fixtures below the folders do not count.
- One place decides: `offloadCheckoutTestV1`, which `repo stage test`, the landing and the Rust gate all use. Such a changeset returns `local`, reason `start-code`, `submitted: false`; no fleet call. The gate then runs it on the requester.
- Law tests: every folder is there, every lock file still holds its symbol and lies in the list, a listed changeset reaches no scheduler.
- **Imports watched, one step:** of the five files under `walked` (trampoline, promotion, retention, overlay builder, door entry), static and `import()` with a literal path. A build file outside the list must be one of the 16 names in `🧪️tests/🧫️reviewed.json` (limit 25). The worker folders stay on the list without their imports: the installed worker's text decides there.
- **This is not the closure.** The full closure from the five files has 140 build files outside the list statically and 1048 with `import()`. It is pulled in by: `🚪️door/🟦️.ts` (its `import()` of the command doors: fleet status 273 files, test file 173), `🏛️sealed/🔁️promoter/🎟️capacity` → `🌡️host-capacity` (245), `🚉️land/🪟️overlay` → `🚉️land/🟦️.ts` (133), `🚦️trampoline` → `🧭️invocation` (42). A new import two steps away is not noticed.
- From then on, stages like the two above are tested on the hub only.

## 16. `publishing-holds-a-broken-file-stage` (17 files, after `test-copies-never-publish-stage`; `.ts` parses, oracle run, no test or type check run)

**Fault** (read; red on live at `🏛️sealed/🧪️tests/🚦️trampoline/🟦️.ts:64`): `current` meant "wait for the lock" and later also "only the current sources", so `SEMIO_REPO_SEAL=promote` refused a file it should hold.

**Two words.** `wait`: waits for the lock, never leaves with a drifted snapshot, reuses a stored one only when it is witnessed; holds broken files and torn spots. `exact`: the same waiting, plus no proven bytes, no held file, no hole, no move of the tree. A command that needs the current sources asks both; the promote mode asks `wait`.

**Holes** are held, as in the ordinary path today (a hole is proven bytes for a file the live tree does not have yet, named in the output); refusing them in the promote mode would keep the very fault, one kind of file further.

**The witness** (`exactSource`) is written by an `exact` publication, and by a `wait` publication only when nothing is held, no hole, and the tree has not moved. It has to be: the promote mode is how a worker gets a witnessed snapshot. A plain publication writes none, as before.

| reader of the witness | with a held file or a hole |
|---|---|
| a `current` command (`repo-mcp:install`), start and final check | does not run it: promotes asking `exact`, is refused (75) or adopts |
| `promotion`: reusing a fresh or a peer's snapshot under `wait` or `exact` | captures again |
| `sealedLiveExactV1`, the worker's proof before a test | `source`, naming the entry and the held files |
| the worker after its promotion ended 0 | **new** `sealedUnwitnessedV1`: not ready, fault and detail name entry and files. Without this, exit 0 would now mean "exact" when it no longer does |
| `readyServingSealedV1` | reads other machines' serving verdicts, which come from the proof above; no receipt |

Unchanged: a file that parses but cannot be loaded is refused, and so is a tree without proven bytes.

**The gap after a publication fails closed** (`sealedUnwitnessedV1`): no pointer ("not published"), no readable receipt ("no receipt"), held files, or published while the tree moved. No entry may be missing: the promote mode publishes the door and every kernel, the same set the proof reads. The worker's port takes the check as a parameter, so its laws with a script in place of `repo` pass a stub.

**The 104 `(capture)` refusals** (read; I did not read the hub's records). The row `(capture)` with "tree incomplete or changed" comes from two checks that now apply to `exact` only: no tree, and a tree that moved after the capture. So yes: the promote mode no longer throws such a publication away, it goes out without the witness. A tree that changes imports during *every* capture is still refused ("kept changing"), as before.

**Is it a loop?** No new one, and no tighter than today's. Without the witness the worker's port answers not ready with a fault, as exit 1 did. The flight then: a promotion nobody waits for is put off until the inputs stood still 90 s plus the worker's offset, at the latest 10 min plus offset after it fell behind; with unchanged inputs the failed answer is reused with a growing delay. **What does not brake, today or now:** a job that waits promotes at once, and once a worker is 10 minutes behind on a tree that keeps changing, every ask with changed inputs promotes again. What is new is that each such run now writes a publication.

Five publications in a row (`🧪️tests/🌀️moving-tree`, counted by reading, not run): an edit that keeps the imports during every capture, 5 captures, 5 published and witnessed (it is read again and is current); new imports during every capture, 20 captures (4 each), none published; an edit after the capture, 5 captures, 5 published, none witnessed.

The generators take the live text, apply earlier stages that still fit it, and stop with one line when a change does not fit (checked against `shared-generation-says-what-holds-stage`, whose lines still match).

Tests: the red case unchanged; `🏛️sealed/🧪️tests/🤝️wait-exact` (clean, broken, hole, unloadable, by all four askings, and a held publication refused to a strict asking); the existing laws that passed `current: true` to a publication now pass both words, and the fixture promoter forwards both.
### 16.1 Rebuilt on `promotion-survives-an-edit-stage` (26 files, `after` it; parses, oracles run, no test ran)

`exact` stands wherever that stage had `current` without `behind`; `behind` is gone, it means "not `exact`, with a moment". The moment and its check stay. Changes this needed: (1) a file the publication holds at proven bytes is left out of the moment check, which would else refuse every held publication; (2) the proof's first reading goes on past a file whose imports cannot be followed, else a missing import target would end a promote run instead of being held as a hole; (3) a promote run without a moment still refuses a moved tree, so nothing unproven is published from a shared reading; (4) the witness needs `wait` or `exact`, an unmoved tree, and nothing held.

**A held file: is it still "never a mixture"?** **No, and it should not be called one moment.** The published set is: every file as the proven moment holds it, **except the held files, which are their last proven bytes**, older text. It is a deliberate, named mixture: the set as a whole passed syntax, imports, schema and load together, which is what the old "last proven" path always did. Where a reader sees it: `held.json` beside the manifest, tied to the digest, with path, live digest and proven digest; the receipt's tree row of that path carries the proven digest; the receipt does **not** list the held paths itself and carries no `exactSource`; the run says "held back"; the worker's proof and its gap name the file. Law: `🏛️sealed/🧪️tests/🧷️held-in-a-moment` (held file proven bytes, every other file the moment's, named in `held.json`, not witnessed). If two tools hold different proven versions of one file the group is incoherent and nothing is published.

### 16.2 Landing order, all open stages of this line

| # | stage | restarts | renews the tools | note |
|---|---|---|---|---|
| 1 | `promotion-survives-an-edit` | `cache` | yes | first: publishing is what is broken |
| 2 | `shared-generation-says-what-holds` | none | no | a test |
| 3 | `lent-cargo-books-what-it-needs` | `cache`, `scheduler` | yes | |
| 4 | `type-check-books-its-peak` | `cache`, `scheduler` | yes | after 3 |
| 5 | `publishing-holds-a-broken-file` | `cache` | yes | **rerun its generator after 1 to 4**; checked that it then applies |
| 6 | `start-door-test-in-seven` | none | no | rerun after 5 |
| 7 | `job-has-its-own-tool-store` | `cache` | yes | rerun after 5; holds the 12:08 hand change |
| 8 | `job-is-denied-the-real-store` | none | yes | rerun after 7; **only after its trial** |

The worker's file of the checkout test is shared by 3, 4, 5 and 8: theirs come first because my generators rebuild themselves and take the live text. `job-copy-has-its-own-semio` no longer fits live (the stage runner moved); it is outside this line and needs a rerun before it is handed over.


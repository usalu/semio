# Offload saturation, 2026-12-22

**The goal is not met.** Sustained running actions stayed below the 8 measured earlier, and refusals did not fall.
No live source was edited, nothing was landed or restarted, and no commit was made. Landing now waits for install A's
promotion (about 2026-12-23 13:30).

Times are hub local time unless marked UTC (local = UTC + 1 h).

## Before and during the load

Two samplers, two different quantities. Do not mix their rows.

`repo fleet status --section=hosts`, once a minute. "Queued" here is **not** remote actions: it is the sum of each
worker's local memory-gate waiters.

| | before (22:22–23:15, 54 samples) | with `land baseline` (23:16–23:52, 36 samples) |
|---|---|---|
| running, average / max | 2.5 / 9 | 4.1 / 17 |
| queued (worker-local), average / max | 35.8 / 50 | 40.5 / 53 |
| workers refusing, average / max | 5.4 / 10 | 6.8 / 11 |
| worker samples at `critical` | 0 | 2 |

Scheduler `/v1/fleet/load`, every 15–30 s from 23:22 to 23:56 (130 samples):

| | average | max |
|---|---|---|
| executing units | 3.5 | 14 |
| queued actions | 1.7 | 9 |
| workers serving (of 16 reporting) | 2.7 | 8 |

There is no scheduler series from before the baseline, only single readings: 0 executing with 32 queued at 22:51
(coordinator), 9 falling to 5 at about 22:55.

Offload counters (lifetime totals): `out` 78755, `fellBack` 20369 and `refused` 5103 did not move in either window;
`reason/not-portable` rose by 6 before and 4 during. There was almost no compiler-unit traffic tonight, so no change in
rustc fallbacks can be claimed. The last busy hour in the receipts before the freeze: 830 offloaded runs against
98 declined or fallen back (about 89 % offloaded).

The two `critical` samples (g1-m01 at 23:20, g1-m07 at 23:23) lasted one sample each. Both rows showed 0 remote
actions running, and neither machine returned a baseline verdict.

## `land baseline`

Started 23:15 local, fleet only: the driver's local test port throws, so no test file ran on the hub. **Stopped at
23:59**: g1-m20 had less than 19 GB of disk free (18.89 GB) and the driver cannot exclude a worker. The narrowed list
the coordinator then asked for (188 test files of eight prepared stages, `offload-saturation-stage-files.txt`) sent no
request.

- Remote answers: 23 passes, 1 red, 173 `no-idle-machine`, 7 `infrastructure`.
- 84 results were `unverified`. They are not written to the ledger, so a later run repeats them.
- A refused file was retried up to 5 times. At this refusal rate about 4600 files could not finish.
- All 24 remote verdicts in the first 33 minutes came from three workers: g1-m18 (16), g1-m14 (4), g1-m16 (4).

## Large reasons, with evidence

1. **Workers do not serve (first limit now).** 81 % of worker samples in the first 16 minutes said `promoting`;
   g1-m07, m08, m21 and m22 never served in that window. `promoteImplementationV1` remembers success per replica cut
   (`settled===cut`), so any edit anywhere makes every worker unknown again, reported as "promoting for 0 s", and
   starts another `SEMIO_REPO_SEAL=promote`. fleet-recovery had already diagnosed this and was fixing it
   (`serving-fix` F1–F3, see its shared note). I did not verify whether that fix landed before the freeze; the
   behaviour was still present after it.
2. **`infrastructure` in the baseline:** `Fleet observation exceeded 8000 ms waiting for readiness records
   (/Users/Shared/semio-store)`, 7 answers. The hub's swap was 12.1 of 13.3 GB when read.
3. **`infrastructure` in the last 24 h of receipts:** content store answered 507 on memo (233) and on storage (96),
   deadline (166), offer preparation (121, by design). The 507s did not occur in the last hour measured.
4. **`local-slot.fleet-idle` (9680)** is historical: last written 2026-12-18 11:11 and fixed then.
5. **Headroom refusals.** This was first put down to unmeasured grants being booked in full, which holds only for a
   grant's first 300 s. See "What holds the memory on the workers" below.
6. **The "32 queued" at 22:51** were worker-local gate waiters, not remote actions. The scheduler was not the
   bottleneck.

Next limits once workers serve, in the order the evidence suggests: eligible memory on the workers (refusals showed
1–2 of 17 with headroom), then the submitter (hub swap, and the 8 s observation deadline).

## Grants without `observedMegabytes`

**Cause, shown on the hub.** A `tooling publication` grant (2048 MB) is never measured while it runs, because its
holder's event loop is blocked. Watched once a second, every such grant went 5–23 s with no heartbeat since admission,
while its process was busy. Native stack samples of three of them show `openat`, `lstat` and `getdirentries` on the main
thread. A CPU profile of one `SEMIO_REPO_SEAL=promote` run puts about 10 of 14 s in `sealedTreeDriftV1`
(`🏛️sealed/🟦️.ts`), which walks the sealed tree with synchronous calls, twice. The same blockage starves the
publication memory guard (`promotionMemoryGuardV1`), so it cannot stop a run that outgrows its grant, and its learned
peaks are probably too low: do not lower any reservation from them.

**Fix, staged in `~/.local/share/semio/drift-yield-stage`, not landed.** `sealedTreeDriftYieldingV1` runs the same
comparison and gives the event loop a turn every 128 entries; the publication path uses it.

- New law in `🌳️drift-session`: the yielding comparison equals the blocking one on edited and removed files, and a
  timer runs during it but not during the blocking one. It passes. The expected changes are in `🔁️turns.json`.
- `repo land check`: declared tests passed (on the hub), suite law passed. **Type check NOT VERIFIED** (no eligible
  worker, then the 670 s host budget ran out). `lock-sync` failed, as it does for any changeset today
  (cache-hits' `stage-landfix`). The gate therefore refused; nothing was applied.
- The sealed tests behave identically with and without the stage. Four tests fail both ways (named exports, verified
  capture, import closure, shared generation) and the trampoline file is interrupted both ways.

**Limits of this result.**

- It frees less than the booked figure: measuring removes from the booking only what the holder already holds. The
  rest of the reservation stays booked until the grant is 300 s old; after that an unmeasured grant is charged
  `max(1024 MB, 25 %)` of its reservation. The "about 14 GB fleet-wide" read earlier is booked memory, not memory this
  would free.
- **On workers, none of the unmeasured grants can be tied to a publication.** Their published rows carry no label, and
  my samples hold no worker command grants over time. In one snapshot after the load (2026-12-23 about 02:00) 14 worker
  grants were unmeasured, 10 of them `command`. Only 2 of the 10 had the publication's 2048 MB reservation, and 7 were
  older than 60 s (up to 5146 s), while the publications watched on the hub ran for at most about 23 s. So the fix is
  shown to help the hub only. **It is not urgent and should land after the serving fix and the held pass.** Unmeasured
  `cargo` grants have native holders and are not covered either.
- Not measured: the effect on refusals. That needs the stage landed.

**Install A.** `~/.ffab` holds an older `📤️promotion/🟦️.ts`: it lacks the proofs change that is live since 00:02. My
change applies to it without conflicts, but the staged file is based on the live one and no other stage I found lists
it, so no second stage is needed. A variant built from the `~/.ffab` copy would remove the proofs change if landed.

## `cargo check` booking

- `cargo check` is booked at 6144 MB because the operation catalogue declares `memoryMegabytes: 6144`, and a declared
  need wins over the peak the machine learned (`remoteExecutionNeedMegabytesV1`: declared, else learned, else class).
  The learned value can therefore never lower it.
- **No real peak was measured, so no correction is staged.** Two attempts at measurement: 8 runs found no ready
  worker and started locally (stopped by the driver), and the 9th waited in the scheduler queue for over 30 minutes
  without a `fleet:cargo` grant ever appearing.
- Indirect figures, not a basis for a number: rustc unit peaks recorded on the hub (1828 units) have p99 344 MB and
  a maximum of 976 MB; 63 `fleet:test-file` readings have a median of 491 MB and a maximum of 1186 MB, booked at
  1300–1536 MB.
- Proposed design once peaks exist: keep 6144 MB as the enforcement limit, and book `learned peak of this workspace,
  else 6144`, the way `measuredBy: "paths"` already does for test files. The learned peak has to be keyed by
  workspace: one per-class value would let a small workspace under-book a large one.
- Measuring it needs serving workers; `offload-saturation-units.ts` already records every `fleet:cargo` grant's
  `observedMegabytes`.

A later attempt by fleet-native-green (`cargo check --lib .`, default memory, hub fallback off, nine attempts from 23:23 to
00:55) was not taken by any worker either.

## Red tests by cause

| Cause | File | Status |
|---|---|---|
| Unknown: timing under load or a real defect | `process/🎛️owned-execution/📥️capture/🧪️tests/⏱️deadline/🟦️.ts`, "a foreign signal still cannot replace the lease control signal" (g1-m14, ran 60 s) | seen once; the re-run was declined (pinned to absent g1-m03), so not reproduced |
| Type errors (TS2769, TS2339) | `…/🛠️tools/🔏️authorizers/🧪️tests/🧊️memo/capture-structure.test.ts` | in the ledger; not a native crate, so not handed to fleet-native-green |

No native build compile error came out of tonight's runs: no `cargo check` ran on a worker.

## Defects found, not fixed

- `repo fleet run cargo check --on any` runs on the submitting machine by default when no worker is ready.
  `SEMIO_FLEET_RUN_FALLBACK=off` prevents it. I missed that control; blocker `g1-server-1327` asks for it and is wrong
  on that point.
- The `workspace` argument of `cargo check` must be a directory; a `Cargo.toml` path becomes `Cargo.toml/Cargo.toml`.
  `--workspace=…` is rejected.
- The client pins a worker that is absent (g1-m03) and the request is declined with others free.
- A remote test file can spend minutes waiting for "tooling publication" memory (300 s, then deferred) before it runs.

## What holds the memory on the workers

Read only, 2026-12-23 03:33–04:37: 193 samples per worker, every 20 s, of the records each worker publishes in the
fleet store (g1-m10, m11, m14, m16, m18; 16 GB each). No job was started. MB throughout.

**Short answer.** No booking correction makes a 3600 MB job fit reliably. The limit is memory that is really held,
much of it by processes that hold no grant, so **nothing is staged**.

### The floor that applies

A lent job fits by memory when `available - floor - lane - pressure charge - (booked - held) >= 3600`.

- Floor: **3276** (20 % of 16384).
- Light lane: **1024**, lent to fleet jobs only while no small request waits and no small grant uses it.
- Pressure charge (compressed and swapped memory): **1228**, its cap, in the median on all five.
- So a 3600 job needs **8104 available with the lane lent, 9128 without**, even with nothing else booked.

| | m10 | m11 | m14 | m16 | m18 |
|---|---|---|---|---|---|
| available, median | 8906 | 6873 | 7107 | 7244 | 6976 |
| samples with 8104 or more | 118 | 7 | 13 | 37 | 0 |
| compressed / swap used, median | 2996 / 1299 | 4365 / 578 | 3532 / 1474 | 2731 / 1853 | 2546 / 1875 |

### 1. Booked memory that is not used

| median | m10 | m11 | m14 | m16 | m18 |
|---|---|---|---|---|---|
| booked | 4449 | 4235 | 3341 | 5275 | 5314 |
| measured unused (booked minus observed) | 953 | 1510 | 725 | 1278 | 1225 |
| booked without any measurement | 0 | 0 | 1536 | 0 | 2048 |

### 2. Who holds it

Booked by grants, median (columns do not add up, each is its own median):

| | m10 | m11 | m14 | m16 | m18 |
|---|---|---|---|---|---|
| fleet jobs | 0 | 0 | 0 | 0 | 0 |
| standing roles with a label | 0 | 0 | 0 | 0 | 0 |
| interactive services and unadmitted runs | 2721 | 3669 | 977 | 2775 | 2884 |
| of that, observed | 1672 | 2932 | 626 | 2653 | 1662 |
| `command` / `cargo`, owner not published | 1446 | 538 | 2043 | 2308 | 2429 |

Fleet jobs peaked at 1780 booked; they are almost never running. I count interactive services and unadmitted runs as
the machine's own agents. That is an inference: the records name no starter, and at least one of these grants is a
standing `graph-service` (age 20 h on m11).

Held **outside any grant**, median process footprint:

| | m10 | m11 | m14 | m16 | m18 |
|---|---|---|---|---|---|
| fleet daemon tree (standing roles) | 4090 | 4170 | 3655 | 4508 | 3897 |
| of that, `repo replica run` | 2902 | 2895 | 2467 | 3217 | 2827 |
| Claude | 1900 | 1636 | 1963 | 1871 | 1845 |
| git fsmonitor | 517 | 1021 | 107 | 720 | 898 |

The replica daemon is the largest single holder (up to 4226). Footprints include compressed pages, so freeing 1 GB of
it would raise `available` by less than 1 GB; how much less is not measured.

### 3. Would 3600 MB fit with every grant booked at its peak plus a margin?

**No.** Peak = highest `observedMegabytes` of the grant in the hour, margin `max(256, 10 %)`; grants never measured
stay as they are. Samples (of 193) in which 3600 fits, and the median spare:

| lane lent | m10 | m11 | m14 | m16 | m18 |
|---|---|---|---|---|---|
| bookings as they are | 2 (2002) | 0 (792) | 1 (561) | 3 (1068) | 0 (-703) |
| peak plus margin | 2 (2294) | 2 (1425) | 1 (904) | 3 (1268) | 0 (-676) |
| nothing booked beyond observed (unsafe bound) | 118 (4402) | 7 (2369) | 13 (2603) | 42 (2912) | 0 (2578) |

With the lane kept (not lent), peak plus margin fits in 0 of 193 on all five. The figures are rebuilt from
`📏️decision/🟦️.ts`; queue order, ramp slots and load are not modelled, so "fits" means by memory only. A correction
would gain a median of about 30–630 MB, which does not reach 3600, so none is staged.

### Running grants, one sample each (the median by booked total)

`operation (label), priority: booked / observed, age`. A dash is no measurement.

- **m10** 04:20: command interactive 1688/1688 2623 s; interactive-service 806/537 876 s, 789/526 650 s, 779/519
  864 s; unadmitted-run lent 387/131 361 s; cargo-growth (unit-growth) batch 0/0 710 s.
- **m11** 04:34: unadmitted-run lent 2417/2417 2050 s, 662/17 89 s, 162/81 3675 s; interactive-service 512/301
  5563 s, (graph-service) 482/241 72287 s.
- **m14** 04:26: command batch 1536/- 35 s; unadmitted-run lent 1024/858 164 s, 585/585 70 s, 196/98 139563 s.
- **m16** 03:37: command interactive 2518/2518 3951 s; interactive-service 4 × 512/274–286 14435–26224 s; command
  batch 505/249 201 s; unadmitted-run unknown 204/102 34976 s; cargo-growth batch 0/0 3603 s.
- **m18** 04:16: command batch 1024/- 1316 s, 1024/- 2113 s, 380/380 175972 s; interactive-service 1024/732 16637 s,
  4 × about 465/232 about 16300 s.

### Waiting requests ahead of fleet jobs

**Not obtainable.** The store publishes running grants, not waiters, so their owner and class cannot be read without
starting something on the worker. That waiters exist shows in the `build-agent` log tails, which refuse for
`queue-order` as well as `memory`:

| distinct refusal lines read in the hour | m10 | m11 | m14 | m16 | m18 |
|---|---|---|---|---|---|
| memory | 6 | 10 | 22 | 14 | 13 |
| queue-order | 0 | 4 | 20 | 0 | 2 |

### Which commands have `observedMegabytes: null`

They are `command` and `cargo` grants of priority `batch`. Published rows carry no pid and no program, so **the exact
command cannot be named from the store**, and none can be tied to a publication.

- m10, m16: `cargo` grants reserving 1472, up to 394 s old, whose start coincides with the remote-execution sidecar.
- m14: `cargo` and `command` grants up to 1551 s old, starting with `cargo` builds and checks of `.cache/native-mcp`
  (a local agent's work).
- m18: `command` grants reserving 1024, up to 2251 s old; only `git` reads or nothing listed started with them.
- m11: one `cargo` grant reserving 1360, up to 1179 s old; no listed process.

"Coincides" is a start time within -15 to +30 s, not proof of ownership. Under 300 s such a grant is charged in full,
later `max(1024, 25 %)`, which for reservations up to 4096 is 1024.

### What would help next (not done)

1. Find what the replica daemon retains: done, see the next section.
2. Publish pid and program name in grant rows: staged, see below.
3. Lowering the floor or the pressure charge would admit more jobs on machines that already swap; I do not
   recommend it without a swap measurement under load.

## What `repo replica run` keeps in memory

Read only, 2026-12-23 04:40. Filed as blocker `g1-server-1338`, noted on `g1-m22-123`; no code change prepared (the
engine belongs to agent 938be06a).

- Hub daemon after 12 h: footprint 2.5 GB (peak 3.8), 1.8 GB in 11.6 million live allocations.
- Its `state.ckp` (268 MB; m15 and m20 report 267 MB) has 1,293,563 paths: 397,267 put, 108,041 link and **788,254
  delete rows**. Of the delete rows 706,358 are old `.git/objects`, 43,776 ticket files, 11,282 `.cache/f/index`.
- The rows are held twice, in `Replica.files` and `Replica.manifest`, both keyed by the path string, and each persist
  copies them again (`snapshot()`). `BookCompaction` cannot drop a path that still has a row.
- It does not grow with uptime: 1.8–2.9 GB at 0.5 h (m10, m15, m20), 2.0–3.6 GB at 8–37 h. Within the sampled hour
  it moves by about 1.5 GB on one machine.
- Smallest change proposed: drop delete rows of `.git/objects/` once every origin's cursor is past the delete. The
  live-row proof digest already leaves deletes out. Saving estimated at up to about 1 GB, **not measured**; the owner
  has to check that no verdict needs such a tombstone.

## Stage: pid and program in the published grant rows

`~/.local/share/semio/grant-program-stage`, not landed. Rows gain `pid` and, when the process table names it,
`program`: the executable's base name from `ps -o ucomm=` / `comm=` / `tasklist`, never arguments or environment,
dropped unless it matches `programPattern`. Only the `published-grants` module changes; the readiness sidecar is
untouched.

- The module's tests pass (8) with the staged files copied to a scratch folder and imports pointed at the live tree,
  including a real child process started with a secret argument and environment variable, neither of which appears.
- The sidecar's `grants-mirror` test passes (2) against the staged module.
- **Not run:** the type check and `repo land check`. macOS only; the Linux and Windows listings are covered by
  parser fixtures, not executed.

## A mistake on the hub

While testing the stage, a test command matched no files and `bun test` started the whole suite inside the land scratch
overlay on the hub. My 600 s limit killed it (exit 137). No process of it remained. Hub swap read 17.2 of 18.4 GB just
after; it was 12.1 of 13.3 GB earlier, and I cannot say how much of that growth the run caused.

## Scripts in this folder

- `offload-saturation-baseline.ts <root> <out.jsonl> <width-file>`: fleet-only, resumable baseline. Write `0` into the
  width file to stop new requests.
- `offload-saturation-units.ts <root> <out.jsonl> <seconds> <samples>`: executing, queued, serving and fleet grants.
- `offload-saturation-cargo-check.py`: fleet-only `cargo check` submissions.
- `offload-saturation-sample.py`: the one-minute hosts and counters sampler.
- `offload-saturation-guard.py`: stops the baseline on memory `danger`, a stale daemon or low disk on m14 and m20.
- `offload-saturation-unmeasured.py`: watches this machine's ledger for unmeasured grants.
- `offload-saturation-replica-state.py <state.ckp>`: rows of a replica checkpoint by operation and folder.
- `offload-saturation-memory-sample.py`, `offload-saturation-memory-analyse.py`: the worker memory samples and figures.

Raw samples are in `🗑️generated/offload-22/` and `🗑️generated/memory/`; the ticket stays open.

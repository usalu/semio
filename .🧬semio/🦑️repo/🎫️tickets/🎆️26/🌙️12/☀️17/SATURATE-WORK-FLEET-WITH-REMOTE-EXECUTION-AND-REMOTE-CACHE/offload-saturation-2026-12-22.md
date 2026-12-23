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
5. **Headroom refusals: grants without a measurement are booked in full.** See the next section for the cause.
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
  rest of the reservation stays booked. The "about 14 GB fleet-wide" read earlier is booked memory, not memory this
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

Raw samples are in `🗑️generated/offload-22/`; the ticket stays open.

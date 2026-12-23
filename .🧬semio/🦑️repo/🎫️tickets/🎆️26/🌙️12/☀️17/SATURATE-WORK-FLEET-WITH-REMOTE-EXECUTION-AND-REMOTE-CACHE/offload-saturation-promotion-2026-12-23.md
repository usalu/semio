# Why workers stop serving, 23.12

## Figure to beat: share of worker-samples that serve

From my 30 s scheduler samples (only the times a sampler ran; the hub is left out). The hour 09 contains the serving-fix landing (09:11).

| hour | samples | serving | promoting | promotion failed |
|---|---|---|---|---|
| 00 | 215 | 32 % | 68 % | 0 % |
| 09 | 64 | 83 % | 16 % | 0 % |
| 10 | 17 | 91 % | 9 % | 0 % |
| 12 | 26 | 89 % | 11 % | 0 % |
| 13 | 115 | 80 % | 12 % | 8 % |
| 14 | 120 | 78 % | 20 % | 2 % |
| 15 | 74 | 40 % | 51 % | 9 % |

`serving.json` keeps only the current verdict, so there are no records for the hours without a sampler. `🗑️generated/offload-run/serving.jsonl` now records every change (2 s poll).

## Outage 15:16 to 15:32

An unfinished edit (`replication/.../backbone/🟦️.ts` imported two names its sibling did not export yet) made every kernel unpromotable.
Between 15:23 and 15:30 the workers' promotions ended 50 times failed, 2 times sealed. Blocker g1-server-1354. The export appeared at 15:31-15:32.

## Where a promotion's time goes

- A promotion builds the door and 9 command kernels, one after the other on a worker: a worker's promotion runs under a capacity grant, and
  `stageParallelOnHostV1` answers 1 then. The 9 kernels hold 4,600 to 5,150 files each out of 5,238; only the small door differs.
- Hub, full set, 37 runs today: median 88 s, p90 177 s, max 238 s. About 10 s per kernel.
- One kernel without a previous snapshot (scratch store, hub load 36): 14 to 23 s: capture 1.4 to 2 s (plus 6 s when all file contents are new),
  validate (import, export and schema checks, strict parse) 9 to 13 s, load check and publish 2 to 3 s. 1.0 GB resident.
  A real promotion validates only the affected files, so its split is smaller there and is NOT measured.
- Memory gate: workers showed exit 75 and the hub has runs of 300 s; how much of a normal promotion is waiting is NOT measured (no worker run logs here).

## Lever 1: keep serving the previous state

- `detectWorkerCheckoutTestsV1` passes no `previous`. The content-addressed state (`🏛️sealed/🌳️state`, `ownSourcesUnaffectedV1`) exists as a library.
  No snapshot retention problem: while a promotion runs the pointer still names the old group, which is complete.
  A pin mechanism exists to run it (`repinPartitionGroupV1`, `SEMIO_SEALED_PARTITION_PIN`).
- The rule "this command's sources are unaffected" would almost never hold: the 9 kernels share their sources, and 15 of 16 promotions
  since 12:30 changed 6 or 9 of them.
- A rule that does hold safely: the requester names the digest of the implementation it runs itself; the worker serves when its own current
  group has the same digest. Same tool on both sides, so no mix. It covers a blocked live tree (today's outage) and a requester that has not
  promoted yet. It does not cover a normal landing, after which the hub is ahead.
- NOT verified: that the same sources give the same digest on hub and worker (the record holds the root path, which is equal on both).

## Lever 2: shorter promotion (the larger one for normal landings)

1. Stage kernels two at a time on a worker when the grant covers it (about half the time; needs 1 GB more).
2. Validate the union of the 9 closures once per generation instead of 9 times (largest part of a cold kernel).
3. Every kernel changes with most landings, so "build only the changed one" gives little.
- A test job needs the whole group: `test-file` belongs to a kind that pins every kernel, so serving after two kernels is not possible today.

## Lever 3: collect edits

51 promotion rounds on the hub today; only 5 were followed by the next within 120 s, 15 within 300 s. The single flight already merges what
arrives during a run. A window of a few seconds would save little; its use would be not capturing a half-arrived change.

## Proposed stage

1. Request carries the requester's door digest; a `previous` state port in the worker (rule above), with vectors in `🍽️serves` and tests.
2. Parallel staging under a grant (policy value and `stageParallelOnHostV1`), with the existing policy tests.
3. Then measure the validate phase on real promotions before changing it.

## Corrections and later findings (supersede the sections above)

- Validation is small in incremental runs (affected-only checks under 0.7 s per kernel, usually under 0.1 s); the 9 to 13 s figure was a cold run. Syntax is already memoised. "Validate once" and parallel staging are not built: both checks are synchronous JS, so two in parallel would not halve anything. The "Lever 2" section above is wrong.
- Repeated per-kernel costs in an incremental run: capture 1 to 2 s, drift stat of about 5000 files 1 to 2.5 s, content put and touch about 0.6 s, load check 1 to 4 s. Sharing drift stat and touching would save an estimated 2 to 3 of about 10 s.
- "Kernels per job class": test-file, typecheck, cargo check and test-rust all route to the `runtime` kernel, which pins all 9 kernels for nested commands. Serving one class from a subset of kernels is dropped.
- Digest equality hub to worker: verified 2026-12-23, all 10 entry digests and the loader identical between the hub and g1-m16 after the same promotion (earlier: g1-m14 door equal to the hub's door of 09:11 to 13:41).
- Plain actions (declared rustc units and command actions) never reach the sealed implementation; their inputs are digest-checked from the content store. Stage `plain-action-serving` lets a promoting worker keep taking them (decided by the scheduler only; 56 % of worker action grants in my samples).

## Lever 1: serving a held sealed group (stages implementation-digest-1 and -2)

- A requester names the digest of the sealed group it runs (`implementation` in the request and the control property `semio-implementation`). A worker that is not serving offers the digests of up to four whole groups it holds pinned; the scheduler places the job there; the job runs with that group, inherited by pin, so it captures and promotes nothing.
- Order: `plain-action-serving`, then `implementation-digest-1`, restart of the hub scheduler and all worker agents, then `implementation-digest-2`. Sending the digest earlier makes old code decline every test file.
- Proof on this machine: `repo test-file` on an older held group passed a real test file; with a wrong door digest the run is refused ("Strict inherited partition admission required"). A pin without its owner variable is dropped silently by the trampoline (found by that control).
- Limits: a requester started through a named fleet run pins only the runtime kernel, so its digest matches no whole group and it waits as before. A worker must itself have published the requester's group at some point; a worker that skipped that promotion cannot serve it.

# Why `repo run os-hub:dev` reads the graph for 40 to 60 minutes

Date 2026-12-08. T = this ticket folder, B = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`. Evidence: `T/🗑️generated/hub-dev-2026-12-08-{j,k}.log`, `ghr-base-1.*` (planning-only run), `ghr-test-*`, `ghr-typecheck.*`, `bench-imports-capture.ts`.

## 1. The two questions

### `source.inventory.imports` is not slow, the label is sticky

- The heartbeat prints the phase started last (`profileCurrentPhaseV1`), not a phase that runs. The imports phase is the first profiled step after the plan; nothing is profiled after it, so the label stays for the whole run of the command (dev server included). The log proves it: in `k` the first `source.inventory.imports` heartbeat is at 2090 s and `[repository:command] still running after 10 s` follows in the same heartbeat window; in `j` the command had run 10 s before the first imports heartbeat. The imports step takes at most one heartbeat window.
- Measured directly (`bench-imports-capture.ts`, the real repo implementation, 3203 files, own memo directory): cold full capture including the import projection 2780 ms, warm served from the memo 144 ms, `nxAuthorizerCapturedImportsV1` 0 ms (it only reads what the capture computed). The memo is already incremental per file (a file whose bytes changed but whose import shape did not is re-read alone; oracle test `⚡️caching/.../🧪️tests/🧊️memo`, 12 mutations compared with a plain capture) and already skips the walk. A file that gains or loses an import triggers the full walk, 2.8 s. So a content-hash keyed scan cache or parallel scanning would save under 3 s of a 35 to 60 minute wait; I did not build it.
- Why the label never said `(done)`: the rule was "every phase has ended", and an enclosing phase of the front door stays open for the whole process. Fixed (section 3).

### What the 40 to 60 minutes really are (logs j and k)

| | j | k |
|---|---|---|
| Wait in the machine capacity queue before the read (`[capacity] waiting Ns for command`) | 116 s | 2727 s (45 min) |
| `graph.host.plan` until the first imports heartbeat | about 2170 s (36 min) | about 2090 s (35 min) |
| Share of the progress lines of the read: waiting for host capacity (slice grant 0 MB, "reported nothing", capacity decision) | 42 % | 45 % |
| Share: file inventory / store open / sealed-receipt check (`scanning the owners`, `seeding owner facts`) | 31 % | 31 % |
| Share: owners round (`taken N of 1635`) | 22 % | 20 % |
| Slice worker handovers (`handover N of 3`) | 3 per slice | 3 per slice |
| Completed owner checks / verified memo rows at the end | 2211 / 1.65 M | 2289 / 1.27 M |
| Restored owner checkpoints | 0 | 17 to 20 |

So: the hour is (a) queueing behind other agents for memory, once before the read (k: 45 min) and again for every slice worker (675 `granted 0 MB` lines in k), (b) re-doing the inventory pass after each worker restart (2289 owner checks for 1635 owners), (c) the inference itself, about a fifth.

## 2. Why the per-owner records and vouches were not reused across runs

Facts established from the store (`b/g/m/inference/selections`, 46 scope folders) and the logs:

1. `j` and `k` wrote and read per-lane scopes (before the lane-independent scope of follow-up 3 in `graph-snapshot-reuse-2026-12-08.md`). Each run started from an empty `oc`/`np` of its own scope; the 17 to 20 restored checkpoints came from sibling lookup. That is why `k` restored only 17.
2. `k` itself populated the lane-independent scope `79835610…` (1,912 `np` records, 600 MB of `oc` packs, `rr` 1,714 files, written 18:32 to 19:03). The earlier `retained-quota` declines are gone (`np` was empty before, `optional-trace.jsonl` shows the quota fix).
3. First warm planning run on that scope (`ghr-base-1`, `repo run os-hub:dev --dry-run`, started 19:17 on a loaded host): the vouch ledger now opens with `vouched 518 / 689 / 1578`, the final line says `skipped 549,863` row probes, `memo 2244, checkpoint 20, discovery 25` (host log `host-997b652b7cc6.log`). So owners are served from the admission memo and the vouch ledger, not from `oc` (hence "0 restored owner checkpoints" is a misleading counter on a warm run). The inventory pass of the warm run took about 100 s instead of 400 s per pass.
4. What still makes a warm read long: the first owners round reached `taken 1633 of 1635` at 650 s, and then a second whole pass began (round 1 again, `1584 completed owner checks`, 1.2 M verified memo rows) because a handful of heavy owners (`@semio-tech/framework-os-dev` 191 s, `s-dev-composition` 183 s, `framework-rs` 96 s, `os-hub` 43 s in `f/graph-costs/owner-costs.3.json`; ten owners are 60 % of the 1767 owner-seconds) were re-inferred, and a `--dry-run` reads the live tree (no snapshot), so peer edits during the 10 minute read force another pass. A real `repo run` reads a held cut and does not repeat for that reason.
5. The records are already verified by their recorded reads (kind, path, fact) against the held cut through the vouch id `ownerRowsDigestV1(owner, rows, root)`, a digest of exactly the rows an owner read: one edited file changes the id of the owners that read it and no other (test `🪪️owner-vouch/🧪️tests`, CPython oracle). I found no remaining case where an unrelated edit invalidates an owner, so I did not add a second key layer.

Not reproduced, so not claimed: evictions by quota after the follow-up fixes, and any invalidation caused by the snapshot digest (the keys are the graph identity and the selection, not the digest).

## 3. Changes made

1. `B/⏱️profile/🟨️.mjs`: `profileCurrentPhaseV1` says `(done)` as soon as the phase started last has ended, also while an enclosing phase runs (token per start instead of an open-phase counter). A reader of the heartbeat now sees `source.inventory.imports (done)` during the command instead of an apparent hang in imports.
   Tests (`B/⏱️profile/🧪️tests/🟦️.ts`): the existing nested case changed to the new rule; new test with fixture `🧫️fixtures/📍️current-phase.json` (7 orderings of start, end, marker, progress, including the plan, imports, command sequence of a long run) against an independent CPython model. 14 pass (`repo test-file`).
2. `B/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs`: the handover notice printed the policy ceiling (2048 MB) as the threshold, although the worker is given `sliceRecycleHeapMegabytesV1(hostMegabytes)` (1638 MB on this 16 GB host). The log line "reached 1646 MB, above the 2048 MB threshold" was self-contradicting, which hid that the threshold, not a leak, forces 3 handovers per slice. Now it prints the threshold the worker received. Test `B/🏡️resident/🧪️tests/♻️recycle/🟦️.ts` asserts it equals the worker's environment value (3 pass).

## 4. Measurements

| | Before | After |
|---|---|---|
| Imports capture, cold (3203 files) | 2780 ms | unchanged (no change needed) |
| Imports capture, warm | 144 ms | unchanged |
| Cold planning of `os-hub:dev` (run k, real run) | 45 min queue plus 35 min read | not re-measurable; no planning code changed |
| Warm planning, `--dry-run`, first run on the populated scope | killed by me at 1540 s: inventory about 100 s, first owners round 650 s, second pass still running (ghr-base-1) | not re-run, no planning code changed |

`repo typecheck --local` on the first two test files did not run: it waited 900 s and then 3000 s in the machine capacity queue for its 4096 MB grant (`exec`, `ghr-typecheck.err`) and was stopped by its `timeout`; the changed `.mjs` files have no typecheck of their own and both tests passed under bun. Run it again on a quiet host.

Honest limit: the host had 3 to 7 other agents' grants waiting for memory the whole time (`repo capacity status`: 3 waiting, load 7 to 10), and every planning run is dominated by that queue. A run after the changes would measure the same queue. The planning speed itself was not changed.

## 5. Follow-up: the three proposals (coordinator request, same day)

Paths below are relative to B (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`) unless they start with `🧰️framework/🔨️modules`.

### 5.1 Threshold from the grant, fewer repeated inventories

- `B/🧠️memory/♻️recycle/🟨️.mjs`: `sliceRecycleHeapMegabytesV1(host, policy, granted)` is now `max(minimumHeapMegabytes, granted x grantShareBasisPoints / 10000)` (new policy `grantShareBasisPoints` 6500 in the schema, English and German description), the host share only when no grant is known. The slice pool passes the megabytes it reserved for the worker (`runWorker`: `reservation.megabytes`) and prints the same value in the handover notice. On this host a 3000 MB grant gives 1950 MB (was 1638), a 4096 MB grant 2662 MB, a 1000 MB grant the minimum 768 MB.
  Tests: `B/🧠️memory/♻️recycle/🧪️tests/🎁️grant` (10 cases, CPython model, 1 pass), `B/🏡️resident/🧪️tests/♻️recycle` (worker environment and notice equal the grant-derived value; 3 pass).
- Carrying the inventory into the fresh worker: **not implemented as asked**. What I found: the inventory is already published before the handover (`writeAdmissionMemoV1` runs before `inventoryHandoverV1`) and a fresh worker restores it from that memo plus the vouch ledger (`skipped 549,863` row probes). When the memo does not hold for the tree the worker seeds every owner again (`seeding owner facts`, `scanning the owners`), and that is the repeated inventory; the logs do not say why the memo missed. I added `[graph-memo-miss]` (English and German text, first stale rows, whether a forgotten path refused it, number of handovers so far) so the next run names the cause, instead of guessing a carry format that the memo may already provide. No test beyond the existing loader worlds, which still pass (candidate 2, stale-facts 3, repair-rounds 35, seal-under-churn 5).

### 5.2 Heavy owners first

- `B/🕸️graph/🚪️admission/🟦️.ts`: `ownerAdmissionFrontierV1(weight)` orders the dirty owners of one pass heaviest first (then lexical, pass order untouched); `before(a, b)` replaces the lexical `cursor < name` test that decided whether a re-dirtied owner is still reached in the same pass. `closeBuildOwnerAdmissionV1` takes the weight as its last parameter.
- `B/🕸️graph/📥️load/🟦️.ts`: `selectedOwnerRowCountsV1(scope)` (rows of the stored answer of each owner, counted without paging facts in) is the weight; `B/🕸️graph/📥️load/♻️owner-recycle/🟦️.ts`: `afterHeavy()` measures the heap at once (no interval, no minimum of owners), so the worker hands over right behind the heavy owners and the light ones run in a fresh, small worker. Owners of at least `heavyRows` (50,000) rows use it.
- Tests: frontier order and `before` against a SQL model (120 owners, 3 passes); every closure fixture ends with the admission of the unweighted oracle under two different weights; `afterHeavy` against a SQL verdict table (4 heaps x heavy or not). 5, 16 pass.
- Limit: the weight is the stored row count, so a cold store (no stored answers) orders as before. The heavy owners of the later inference stage (`alone` tier, run last in the parent) are unchanged.

### 5.3 The queue wait as its own line

- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts` `hostQueueWaitedLineV1`, written by the gate (`🎫️gate/🟦️.ts`) right before the admission line when the wait reached the progress interval: `[capacity] command waited 2727 s in the machine queue for memory before it started; that time is not part of the work that follows` and the German line (`queueWaited` in the message catalogue). Test `🧪️tests/⏳️queue-wait` (6 cases, CPython model, 1 pass); the existing wait-notice (16) and gate (35) tests pass. The line appeared in a real run: `[capacity] test-file waited 208 s in the machine queue for memory before it started` (`ghr-test-3.err`).

### 5.4 Measurement before and after (warm `--dry-run`)

| | Before (`ghr-base-1`, no `--memory`, old code) | After (`ghr-after-1`, `repo capacity run --memory=5000 -- repo run os-hub:dev --dry-run`, new code) |
|---|---|---|
| Queue before the read | about 0 s of scheduler queue; slice grants waited 11 to 38 s each | the command stood 1310 s in the scheduler queue (position 1 behind 8 running capacity runs of 3000 to 4096 MB each) and then in the capacity queue for 5000 MB; at 2163 s it was still waiting (`ghr-after-1.err`, last line `waiting 743s ... an earlier request has priority`) |
| Read | inventory about 100 s, first owners round 650 s (`taken 1633 of 1635`), second pass still running when I stopped it at 1540 s | not started: no planning figure could be taken |

The measurement the coordinator asked for is therefore **not obtained**. The 5000 MB was chosen from the measured need (slice grants 3000 to 5717 MB requested, worker footprint 3.3 GB, heavy child 4096 MB), and on this host eight other capacity runs hold 3000 to 5120 MB each, so a 5000 MB request waits behind them for more than 30 minutes; a smaller `--memory` would have been admitted sooner but would not match the need and would be the very restart-causing grant this change is about. The next run on a quiet host should compare `[graph-memo-miss]`, handovers per slice (`handover N of 3` lines) and the plan seconds against the figures in section 1; expected from the changes: a threshold of 1950 MB instead of 1638 MB at a 3000 MB grant, a handover right behind the heavy owners, and the queue wait as its own line.


Typecheck: `repo typecheck --local` was not re-run for the files of section 5 (the earlier two attempts ended in the capacity queue); the touched `.ts` files all executed under bun in `repo test-file`. I stopped my own queued measurement run (`ghr-after-1`) at about 2200 s so it would not take 5000 MB later for nobody.

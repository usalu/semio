# Workers refuse for memory while their cores idle (26 December, g1-server)

Nothing was landed, no live source was edited, no process was signalled, no gate, typecheck or cargo ran. Only reading mesh verbs and reading the store. Readings are from 05:30 to 05:49 CET. `L` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`, `C` = `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/`, `G` = `L/🕸️graph/📥️inference/📦️project-nodes/🌐️owner-pool/`.

## 1. Who books memory

Sum of `grants.json` (`top` rows) over m02, m07, m08, m11, m14 to m18, m20 to m22 at 05:49. MB.

| Operation (class) | Grants | Booked | Reserved | Observed | What it is | Somebody waits? |
| --- | --- | --- | --- | --- | --- | --- |
| `unadmitted-run` (lent) | 28 | 26830 | 22817 | 22711 | trees the warden books because they run without a grant; on the workers mostly owner-pool children | no (pool); other scripts unknown |
| `interactive-service` | 9 | 5152 | 7594 | 3868 | resident services, up to 63 h old | no, standing |
| `cargo` (batch) | 4 | 5805 | 7261 | never read | builds, up to 16 h old | unknown |
| `run-many` (speculative) | 1 | 4384 | 2477 | 4384 | m15 | yes |
| `remote-execution` (lent) | 1 | 2444 | 2560 | 1222 | a remote unit | yes |
| `command` (interactive) | 2 | 2176 | 2176 | never read | young commands | yes |
| `cargo-growth` (batch) | 5 | 2152 | 2152 | never read | growth of a running build | yes |
| `ready-stage` | 1 | 1393 | 1393 | 1393 | readiness | partly |
| `command` (batch) | 2 | 277 | 192 | 213 | resident launchers (m11 31 h, m18 13 h) | no, standing |

No `graph owner pool`, `health` or `maintenance` grant of its own appeared: the pool books only through `unadmitted-run`.

Standing reservations already follow the measured use (`interactive-service` 7594 reserved, 5152 booked; `unadmitted-run` booked = resident). There is nothing worth shrinking there.

On m21 a `cargo` grant (1197 booked, 2429 reserved) is 16 h old, its cargo has 10 s of CPU, and its `rustc` wrappers are equally old. It looks hung. Not touched, not analysed.

## 2. How 4742 MB become 36 MB (g1-m18)

Path: the worker reports `freeMegabytes` = `headroomMegabytes` of `evaluateHostCapacityV1` for a lent 256 MB probe; the scheduler takes `min(freeMegabytes, availableMegabytes - 1024)` less its own `committedMegabytes` (`placementOperationRoomV1`, `remoteRoomMegabytesV1`).

| Step | MB | Left |
| --- | --- | --- |
| sampled available | | 4742 |
| charge for swapped pages: `(5904 - 4096) / 2`, ceiling 1228 (compressed pages: share 10000, no charge) | 904 | 3838 |
| floor: 15 % of 16384 | 2457 | 1381 |
| light lane withheld: 1024 - 128, because a 128 MB `command` grant of 13 h counts as a small request | 896 | 485 |
| reserved but not yet resident (three young pool grants: 49 + 3 + 57) | 109 | **376** |

376 is the result of the real decision function on the reconstructed ledger. The refusal said 36. The remaining 340 are not reconstructed: the scheduler's `committedMegabytes` for actions placed there, or a different sample.

**Counted twice:** nothing, arithmetically. The charge lowers available and raises unmanaged alike, the budget term equals the observed term, and the worker drops its own remote leases before it reports. The unfair part is the lane: with **no** small grant the lent class gets all 1024 MB back; with a resident 128 MB grant it lost 896.

The pool also works against the gate: its floor is 2048 MB (12.5 %), the gate keeps 2457 + 904. It fills the machine to a level at which every remote unit is refused.

## 3. The 4 to 5 GB service tree

m14 (no pool child, `memory.json` `tree`, footprint MB): replica daemon 2358, sidecar `ready` 329, `agent` 181, `pool` 133, `spool` 108, warden 88, worker status 96, healer, fleet status, power, health 125. Sum about 3420. Replica daemon elsewhere: m16 2245, m21 2951, m18 3710.

Without a new native binary only the bun sidecars are movable (about 1 GB per Mac together), and nothing was prepared for them. The daemon needs `replica-memory-stage` and the column tables (`replica-memory-rest-2026-12-24.md`).

## 4. Do the owner-pool children do useful work?

Partly. Healthy children publish (m17 1.4 to 1.6 owners/min, m20 1.6; m18 244 records in 4.7 h) and records are reused per owner even though no wave completed (`graph-refresh-2026-12-26.md`: 755 to 1926 adoptions per read).

A part is stuck: an owner that does not end. The child's lifetime (30 min) is only checked between owners, its event loop is blocked (no beat, so `pool.json` says `running: 0`), the watchdog only looks at parent and lease. CPU time is about equal to elapsed time.

| Worker | Stuck children | Age | Footprint MB |
| --- | --- | --- | --- |
| m18 | 5 | 69 to 92 min | 5858 |
| m02 | 4 | 2.2 to 3.1 h | 4353 |
| m16 | 1 | 65 min | 1125 |

Which owner blocks is not recorded anywhere. The new `start` line records it. That another machine then claims the same owner and hangs too is a guess.

## Stage `~/.local/share/semio/worker-room-stage` (18 files, after `common-batch-4`)

1. **Stuck child ends** (`G`: `🧮️lifecycle`, `🏃️runner`, `🧒️child`, `🚪️exits`, `🧬️schema`; new test `⏰️overdue`). Killed 15 min past its lifetime, exit reason `overdue` with the owner in English and German, later children of this pool skip that owner.
2. **Pool gives room back while the machine is wanted** (`L/🌐️remote-execution/🛰️sidecar/🏊️pool`, `⏸️release-yield/🧬️schema`; new test `📣️demand-room`). The scheduler's `demand` (already sent in the heartbeat, already written to disk) now also reaches the pool: it claims 1536 + (gate floor + charge - pool floor), 2849 MB on m18, like the ask of a read.
3. **Resident small grant no longer holds the lane** (`C/📏️decision/🟦️.ts`, `🛤️light-lane/🦀️.rs`; new test `🏚️resident-lane`). Only a small grant younger than `wait.agingMilliseconds` (5 min) keeps the lane from the lent class.

### Expected gain

| Change | Workers | MB | Kind |
| --- | --- | --- | --- |
| lane | m18 / m11 now | +896 / +960 of remote room; 0 on the other ten | m18 computed with the real function (376 to 1272 at 4742 available); m11 by formula |
| stuck children | m18 / m02 / m16 | 5.9 / 4.4 / 1.1 GB footprint freed | footprint measured; the gain in *available* memory is smaller (much is swapped) and **not estimated**. Freed swap also lowers the 904 MB charge on m18 |
| demand | any wanted worker with pool children | up to what the pool holds above the kept room | estimate, not measured |

### Safety

| Case | Today | Staged | Real use stays under `total - floor - charge` |
| --- | --- | --- | --- |
| resident small grant, lent unit asks | lane withheld | lane lent, as with no small grant | yes: all reservations stay charged |
| small grant younger than 5 min | withheld | withheld | unchanged |
| waiting small local request | withheld | withheld | unchanged |
| short of memory, critical pressure, swapping, warden hold | refused | refused | unchanged |
| pool under demand | - | fewer children | only less use |
| stuck child | holds | killed | only less use |

The test sweeps available 2048 to 12288, four swap levels, seven ledgers and seven sizes and asserts for every admission: `used now + not yet resident + ask <= total - floor - charge`, and that the same ask is admitted when the small grant is marked lent (today's rule).

A small local request that arrives **after** a lent unit is still admitted by the lane and may dip into the floor by at most the lane (1024 MB). This is today's documented behaviour of the idle lane; it now also happens beside a resident grant.

### Limits of the design

- The pool yields by draining: a child finishes its owner first and is drained only from 3 min of age, one per 2 s. Not "at once".
- `demand.declined` goes to every worker, so one declined operation makes all pools smaller for 5 min. Children stay where memory is plenty.
- An honest owner that needs more than 15 min past the lifetime is stopped and skipped by that pool process.
- A pool child stuck now keeps running until the new pool sidecar starts.

## Tests (scratch copy, one bun file at a time, exit 0 unless said)

| Test | Result |
| --- | --- |
| `C/🧪️tests/🏚️resident-lane` (new, Python oracle) | 2 pass |
| `G/🧪️tests/⏰️overdue` (new, Python oracle) | 3 pass |
| `G/🧪️tests/📣️demand-room` (new, Python oracle) | 3 pass |
| `G/🧪️tests/{🚪️exits,🧮️lifecycle,🧮️lifecycle/🚫️unshareable}` | 4, 5, 4 pass |
| `⏸️release-yield/🧪️tests/📣️demand` | 5 pass |
| `C` `🛤️light-lane` (both), `🌱️growth-light-lane`, `🎟️lane-loan/{🟦️.ts,🔒️withheld}` | pass (the managed Python environment was reported missing by two) |
| `C/🧪️tests/🎟️lane-loan/{🟦️.test.ts,🌱️growth.test.ts}` | **fail (exit 1)**, and fail the same way with the base decision file (`fits` instead of `lane-loan`); not caused by this stage, not analysed |

Still to run: `repo stage typecheck`; `repo stage cargo` check and tests of the capacity decision (the Rust change is **not compiled** and has no Rust test of the new cases); the other owner-pool tests (`🎛️one-budget`, `🏋️heavy`, `🌊️early-wave`, …), the sidecar pool tests, the whole host-capacity suite.

## Overlaps

- `common-batch-4-stage`, `head-release-stage` (and batch 1 to 3): `C/📏️decision/🟦️.ts`. Base and tree are built on batch 4; land after it.
- `recycled-queues-stage`, `typecheck-booking-stage`, `graph-refresh-stage`: no common file. Related: graph-refresh changes `project-nodes/🟨️.mjs`, not `owner-pool/`; typecheck-booking changes placement, not the worker's figure.
- `nested-supplement-stage` (`C/🎫️gate/🟦️.ts`): no common file. It lowers what a nested command books, so fewer bytes are withheld from the same ledger. It adds up with this stage.
- `admission-width` (22 December): held back only the head of the local queue and lowered the test-file size. This stage goes further on the same list of deductions (lane), and does not touch its rules. Its note "the largest own consumer is the replica daemon" still holds.

## Not verified

- Any effect on a live worker; the Rust side; TypeScript types.
- m11's lane figure; the 340 MB gap on m18.
- Why the stuck owners do not end, and which they are.
- Whether the m21 cargo of 16 h is waited for.

## Bridge: `restart-replica` against stuck owner-pool children (06:39 to 06:51, asked by the coordinator)

Times are local. Only reading mesh verbs, plus one `restart-replica` on g1-m18. No signal, no sync-off or sync-on, no rebaseline, no edit on any worker.

### g1-m18 preconditions (all held)

| Precondition | Evidence |
| --- | --- |
| no session or person | only the automated `default` session (idle 36 min), no Claude or Codex session; no claim since 24 December; own journal events today only `blockers/g1-m18.jsonl` (all `fleet-readiness`) and one `energy/model/Cargo.lock` at 00:56. The Claude desktop app is open (616 MB, 6 processes, like other idle machines). The session registry forgets after 30 min, so older sessions are judged by the journals only |
| no unpublished or held edits | replica journal 0 bytes, converged with no items. Conflict records: newest 25 December 14:23 (parallel `stdio/dwg` edits), marked retrievable |
| no cargo or test running | scheduler `running 0`, no cargo process. Two pinned tests and one pinned cargo were queued, none running |
| daemon starts | last start 25 December 16:25 went to `running`, no exits; the m12 fault is in none of the logs read |

`restart-replica` at 06:43:22: replica service pid 692 to 39354. New daemon (pid 39441) and execution worker registered by 06:46.

| g1-m18 | before 06:43 | after 06:51 |
| --- | --- | --- |
| stuck children | 5, 123 to 146 min | 0 |
| their footprint MB | 6507 | 0 (pids 17121, 26121, 26269, 27306, 35997 and pool 51385 gone) |
| pool children | 10, `running 0` | 1, publishing again (10 records in 8 min) |
| available MB | 4531 | 5964 at once, 6406 at 6 min, 8139 at 8 min |
| swap used / compressed MB | 5888 / 5011 | 5584 / 1390 |
| grants booked MB | 6836 (6) | 616 (2) |
| replica daemon footprint MB | 3847 | 2211 |
| free MB for a remote operation | about 280, **computed** (available - swap charge - floor - lane) | about 4000, computed the same way |
| scheduler | headroom, running 0, queued 3 pinned | headroom, running 1, queue empty, 0 refusals |

The gain is not only the children: the restart also shrank the daemon by 1.6 GB. The scheduler's own `freeMegabytes` needs its token and was not read.

### g1-m16: not restarted

Precondition 1 fails: Claude session `8b704e17-52bb-4579-ba21-5e38104712bc` is registered in the checkout (last activity 06:34), and the machine's journal shows writes up to 06:47 in `GET-CAD-PLUGIN-WORKING-END-TO-END/production/` (`accept-v19.mjs`, `status.md`). 216 own puts in 6 h.

At 06:49 it still holds 1 stuck child (125 min, 1143 MB, pid 33477), with 6397 MB available. Ask that session before restarting.

## Second round (06:52 to 07:09): m21, m15, m08, m20, m22, m17 — no restart

No verb other than `status` and `log` was used on these six.

| Worker | stuck children | daemon MB 06:52 → 07:09 | hung grant or large holder | available MB 06:52 → 07:09 | decision |
| --- | --- | --- | --- | --- | --- |
| m21 | 0 | 3151 → 3040 | `cargo` 1197 booked / 2429 reserved, 18 h, 10 s CPU; cargo 760 MB and `rustc` wrappers about 500 MB | 6065 → 5852 | **skipped, still to do**: a `common-batch-5a` stage check (`gates5a` runner, cargo of the capacity decision) was `EXECUTING` there from about 06:46 to past 07:09 |
| m15 | 0 | 2565 → 3402 | none | 5681 → 5696 | skipped: Claude session `4e140ac9` in the checkout (active 06:50 to 07:00), 54 own journal writes; also a worker of the stage check |
| m08 | 0 | 2560 → 2152 | none (two `mcp stdio os` services, booked 920) | 6666 → 6622 | skipped: nothing to free |
| m20 | 0 | 2401 → 1731 | worker status app 3838 MB at 06:52, 171 MB at 07:09 | 6355 → 7078 | skipped: nothing to free. The app is its own launchd unit, `restart-replica` does not restart it |
| m22 | 0 | 3213 → 2818 (swings 2.2 to 3.3 GB) | none; a remote cargo running | 5717 → 5973 | skipped: daemon not steadily above 3 GB, cargo running |
| m17 | 0 | 2378 → 2581 | none; a remote cargo running | 6648 → 6401 | skipped: nothing to free |

m21 is ready otherwise: replica running, journal 0, no exits, only automated journal writes, no Claude or Codex session registered (the Claude app is open with 16 processes). Restart it once the stage check has left it; then check that cargo pid 14384 is gone.

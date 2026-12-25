# Lane slots, 24/25 December

## Handover, 25 December 04:30 (read this first)

**Done condition: met.** `cargo check` of a real workspace ended with exit 0 on `g1-m02` (16 GB), 2569 s on the worker, run `20261225T015801872Z-20196-0x7u5j` (confirmed by the coordinator from the run record).

```bash
repo fleet run --on=any --memory=2560 --seconds=3600 cargo check "✏️s/🔌️plugins/🀄️wfc" --language=en
```

3600 s is the maximum; a cold check may not fit, and refusals for memory are common, so repeat until accepted.

| Stage (`~/.local/share/semio/<name>-stage`) | State |
| --- | --- |
| `over-grant-stop`, `cargo-check-floor`, `hold-per-server` | live; complete on m02, m07, m11, m16, m20, m21, m22, not yet m15, m17 (coordinator) |
| `admission-floor` | TypeScript batch 4 of the landing queue |
| `any-absent`, `stale-ready`, `stale-ready-native` (after `stale-ready`), `head-release`, `recycled-queues` | handed to landings, not live at 03:55 |

**Wide run.** Started about 03:50 for 4 h, running detached; nothing watches it. `wide-run-demand-2026-12-25-b.md` holds the 10-minute table (files run remotely, by worker, refusals) and, under "Files", the totals and every file that did not pass. A file without a result was never accepted or not reached. Earlier run (00:10 to 03:00): `wide-run-demand-2026-12-25.md`, 168 files passed. To resume, from the checkout root (`T` = this ticket folder; it skips files already in `results.jsonl`):

```bash
python3 -I "$T/cache-hits-wide-run-drive.py" "$T/🗑️generated/wide-run-b" 2 4 4 l1,l2,l3,l4,l5,l6,l7,l8
```

**Memory.** `worker-memory-slots-2026-12-25.md`. Largest part that is ours: replica daemon plus sidecars (4.1 GB footprint on `m15`, 1.5 GB resident), not returnable without changes in other lanes. Returnable now: the floor margin, 819 MB per 16 GB worker (`admission-floor`).

**Next steps.**
1. Land the waiting stages (`admission-width` and `rebaseline-fix` need a rebase on `policy.json` after `admission-floor`).
2. Repeat the probe `repo fleet status --section=hosts`; so far no rise in used cores or running units.
3. Look into the double booking of a remote `cargo check` (job grant 2560 MB plus 1920 MB for its `cargo`).
4. Check `plan-grant-unfundable` on m07, m11, m21 once `recycled-queues` is live.
5. Read the wide run's "Not passed" list, then delete `🗑️generated/wide-run-b`.

## State 25 December, 03:55

**The "done" condition is met.** `cargo check "✏️s/🔌️plugins/🀄️wfc"` ran on `g1-m02` (16 GB) and ended with exit code 0: finished on the worker in 2569.2 s (cargo's own build 21 min 51 s), run `20261225T015801872Z-20196-0x7u5j`, about 49 min for the requester including queueing.

It took many attempts. Refusals before it: memory (at placement and after accepting), absent workers, queue timeout. One earlier attempt ran 60 minutes on `g1-m02` and hit the 3600 s limit without a verdict; a cold check of this workspace does not fit that limit reliably. The passing run started after I had stopped my own test demand.

The handed-over stages below the first three are still not live (03:55).

| Stage | What | Live at 01:47 |
| --- | --- | --- |
| `over-grant-stop` | stop a remote task above 110 % of its grant when the machine is under its floor | yes |
| `cargo-check-floor` | `cargo check` asks its learned peak (3072 MB unmeasured) instead of 6144 MB | yes (same bytes on m11, m16, m21 as on the hub) |
| `hold-per-server` | refusal holds keyed by request kind and server | yes |
| `any-absent` | `--on=any` asks any worker when the named candidates are absent | handed over |
| `stale-ready`, `stale-ready-native` | a ready record older than 600 s is `silent` | handed over |
| `head-release` | backfill test counted observed memory as released | handed over |
| `recycled-queues` | a recycled, never measured plan load still queues | handed over |
| `admission-floor` | admission floor 20 % -> 15 % (warden resume level): +819 MB per 16 GB worker | handed over 01:15 |

`admission-floor` checks: fleet-floor 5/0; host-capacity suites green except 2 tests that fail the same on live; stage typecheck passed. It shares `policy.json` with `admission-width` and `rebaseline-fix`.

## Numbers, same probe (`fleet status --section=hosts`)

| | 24.12 17:12 UTC | 25.12 00:40 UTC | 25.12 02:55 UTC |
| --- | --- | --- | --- |
| Busy cores | 93.7 of 172 | 84.8 of 182 | 79.8 of 182 |
| Workers reporting | 17 | 18 | 18 |
| Remote execution running / slots | 4 / 110 | 7 / 120 | 0 / 120 |
| Queued | 25 | 15 | 10 |

Three single samples under different load; they show no rise in used cores or running units. The 02:55 sample has no unit running while 10 wait.

## Demand (wide run, 00:10 to 03:00, then stopped)

172 passed results for 168 distinct files of 1110, on `g1-m21` (60), `g1-m07` (60), `g1-m02` (48), `g1-m15` (4). Table per 10 minutes, with refusals: `wide-run-demand-2026-12-25.md`. Most frequent refusals: no idle machine, memory after accepting, absent `m03`/`m08`, queue timeout.

## Supply: memory

Store records at 00:40, 16 GB workers: available minus floor (3276) minus light lane (1024) left 180 to 2709 MB for new reservations.

Census of `g1-m21` while it ran tests (footprint MB, resident in brackets): our bun processes 5232 (1338), system and user apps 3843 (3187), replica daemon 2264 (950), Claude app 1090 (681), cargo/rustc 541 (464). The census of `g1-m16` was refused for memory 29 times.

- **Largest part returnable without a new binary and without ending processes:** the floor margin above the warden's resume level, 819 MB per 16 GB worker (`admission-floor`). It lowers a safety margin: admission now stops at the level where the warden resumes paused work, not 819 MB above it.
- **Larger, not returned:** the replica daemon (2.3 GB footprint) and the idle sidecars with the service host (about 1.9 GB footprint). Both need changes in other lanes or a restart.
- **Open:** one remote `cargo check` on a 16 GB worker holds the job grant (2560 MB booked, mostly lent) and its own `cargo` then asks 1920 MB more; in the log it waited "not enough free memory" before compiling. The worker hands the job grant to the inner command only for carried sources. Handing it over always would cap `cargo` at the grant's 1 job, so I did not change it.
- `g1-m02` held an interactive `command` grant of 1664 MB for 73 minutes with no observed use. Owner not identified.

---

## Update 04:20

- `admission-floor` is in TypeScript landing batch 4 (landing queue); it starts after the two landings now running.
- Coordinator: `over-grant-stop`, `cargo-check-floor`, `hold-per-server` complete on m02, m07, m11, m16, m20, m21, m22; not yet on m15, m17.
- Wide run resumed at about 03:50 for 4 h, 1117 files: `wide-run-demand-2026-12-25-b.md`.
- Memory census of `g1-m15`: `worker-memory-slots-2026-12-25.md`.

# History

## State, 24.12 20:15

Nothing had landed yet. The "done" condition (a `cargo check` verdict on a 16 GB worker) is **not met**.

## Stages (`~/.local/share/semio/<name>-stage`), state 20:15

| stage | what | checks | handed over |
|---|---|---|---|
| `over-grant-stop` | a remote task above 110 % of its grant is stopped after 3 samples while the machine is under its floor. Fixes the 5 stale `need-admission` tests | need-admission 12/0, over-grant 14/0, lease 8/0, remote-execution 18/0; type check passed | yes, queued for batch after the current one |
| `hold-per-server` | blocker `g1-server-1373`: refusal holds keyed by request kind and server | 24/0, 1 skipped; 7 type errors, none in staged files | yes |
| `cargo-check-floor` (after `over-grant-stop`) | `cargo check` asks the learned peak of its workspace (3072 MB unmeasured, never under 2176) instead of 6144 | workspace-peak 5/0, measured 6/0; 12 type errors, none in staged files, all on live | yes |
| `head-release` | starvation: the backfill test counted a running grant's observed memory as what the waiting head gets back | 7/0, without the fix 6/1; type check not run | no: waits for batch 2, then rebase |
| `any-absent` | `--on=any` still asks any worker when the candidates it named are absent | being rerun after `g1-server-1382` | no |

`offload-saturation-stage-cargo-remote.ts` now runs `cargo check <workspace>`. A 16 GB worker admits it only once `cargo-check-floor` is live, because the live worker raises every request to the catalogue's 6144 MB.

## Measured (first)

Before, live code, 24.12 17:12 UTC (`fleet status --section=hosts`): 93.7 of 172 cores busy, 78.3 free, 17 workers reporting; remote execution 4 running of 110 slots, 25 queued.

`cargo check` peaks on the hub (from the morning): part21 232/185 MB, pptx 466/306 MB. Tonight:

- `wav` (613 packages) and `en1993` (1109): no peak. Their `Cargo.lock` is stale, `--locked` ends the run before compiling. So is the root lock.
- `wfc` (377 packages, lock current), cold, on the hub: **peak 2034 MB** for the whole process tree, exit 0, 6 rustc at once, largest rustc 814 MB, 30 min 48 s of building (67 min wall including the wait for capacity). Its grant was 3534 MB.

The one large cold check (2034 MB) is below the floor's 2176 MB minimum and 3072 MB unmeasured value. That is one workspace on one 32 GB machine with 6 compilers at once, so the over-grant stop stays the protection.

## Demand (wide run, 1110 files)

Test files now run remotely, on `g1-m02` only. Before that: 234 batches without one file (99 `unavailable`, 80 `worker-checkout-unavailable`, 49 `worker-registration-missing`, 4 `no-cut`); the driver had asked 3072 MB plus headroom, it now asks 1536 MB on `--on=any`, width 2.

Real failures seen (live tree, each twice):

- host-capacity `🧪️tests/🟦️.ts`, "Invocations ask for the operation, …": `tools setup is a command block`.
- remote-cache: "the detached upload worker starts in the cache root …"; "a restore keeps an output that already holds the cached bytes …" (inode of a unit restored twice).
- "a long compile re-checks the image on a timer …": `rustc failed: No s…`.

## `plan-grant-unfundable` (m07, m11, m21)

Still degraded at 19:4x (`why-not-ready`: stage workspace keeps failing, `cargo` and `run` withheld). Not reproduced: the mesh `log` tails no longer hold the line and `.cache/f/runs` is protected. Asked `fleet-recovery` for the line. Seen in the workers' `build-agent.log`: repeated `worker refused: … memory`.

## Starvation: what is proven

The code fault in `head-release` is shown by a scenario, not by the 18:18 state of the hub, which was not captured.

## `--on=any` and the ready census

The census that arrived with g1-m01's edit lists g1-m13 as `ready` (22 rows): the readiness record offers it, not the cache, which adds at most 30 s under steady use.

## Faults for other lanes

- recovery: readiness blocks most workers (`stage-held` m02, m17, m22; lock of `♻️mit-bestand` out of date on m11; `duplicate key` manifest on m15; disk on m16). `worker-status` logs `Unknown command "/usr/local/bin/repo"` on m07 and m11.
- crates / landings: stale `Cargo.lock` in `.`, `wav`, `en1993`.

## Update 20:45

- `any-absent` handed to landings (batch 4): `waiting.test.ts` 5/0, `fleet-ranking.test.ts` 11/0, stage typecheck passed.
- `head-release` rebased on batch 2: `backfill-horizon` 7/0, `backfill` 5/0; typecheck running.
- `stale-ready` (TypeScript) and `stale-ready-native` (Rust, lands after it): why g1-m03/m08/m10/m13 counted "ready" — a fresh machine heartbeat stood in for a ready record 1083 to 3747 minutes old. A ready record older than 600 s is now `silent`. Tests running.
- Serving (about 20:41, `serving.json` in the hub store): only g1-m07, m11, m15 serve. m14, m16, m17, m18, m21, m22 report `promotion-failed: it exited without an error line`; m02 promoting. Reported to the coordinator; not touched.
- Wide-run driver: recent batches end exit 2 ("waiting for a worker") for that reason.

## Update 22:15

Handed to landings: `over-grant-stop`, `cargo-check-floor`, `hold-per-server` (batch 3), `any-absent`, `stale-ready`, `stale-ready-native` (after `stale-ready`), `head-release`.
None was live yet at about 22:00.

| Stage | Checks |
| --- | --- |
| `stale-ready` | silence 8/0, readiness workers 6/0, dashboard fleet 8/0; refresh 18/1 (same on live); typecheck 1 error (same on live) |
| `stale-ready-native` | cargo test `semio-framework-repo-fleet-readiness` 3/0 |
| `head-release` | backfill-horizon 7/0, backfill 5/0, gate/resident 9/0; typecheck 24 errors (all on live) |

- The hub published nothing to workers from 10:03 to 20:56 (coordinator): today's worker measurements describe this morning's code and must be repeated.
- About 22:00, serving: g1-m02, m07, m11, m16, m18, m21.
- Open: `cargo check` verdict on a 16 GB worker (waits for `cargo-check-floor` to land), "after" probe, `plan-grant-unfundable` (not reproduced).

## Update 23:30

- `recycled-queues` handed to landings. Cause of one `plan-grant-unfundable` path, reproduced in a test (3/1 without the fix, 4/0 with it): a plan load that was recycled and never measured failed after the 90 s broker wait at the deepest cut, where nothing is left to cut or run alone.
- Not proven: that this is the path behind the m07/m11/m21 logs; they carry the same text ("not measured yet ... capacity wait expired") but do not say whether the load had been recycled. Check after it lands.
- The m21 variant "measured 1268 MB, at most 1090 MB" is a different site (grant growth, host short of memory) and is not changed.
- Demand driver restarted for 4 h.

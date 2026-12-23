# Worker memory cuts (16 GB workers, 2026-12-23)

## Result

* Two TypeScript stages are ready to check. Together they free about **300 MB per idle worker** (estimate from measured process footprints), plus about **200 MB per idle MCP gateway** where one only read (m02 has 4, m08 4 with about 1300 MB, m16 4).
* **The target of 1.5 GB per idle worker is not reached by TypeScript alone.** The idle build-agent tree goes from about 900 to about 600 MB (estimate). The largest single item stays the replica daemon (2.3 to 3.5 GB, Rust).
* **Neither stage is verified yet** (see Verification). Nothing was landed, no process was ended that I did not start.

## Candidates

Footprint in MB per worker. "measured" is the size of the process today; a gain is always an estimate until the stage runs on a worker.

| Candidate | Gain per worker | Effort | State | Reaches workers |
| --- | --- | --- | --- | --- |
| Health role: one round per process, only the launcher stays 90 s | ~155 (process measured 158 median, 176-210 after a day) | done | `~/.local/share/semio/health-rest-stage` | landing, at once |
| Graph role on workers below 24000 MB: one adoption round, then rest 90 s | ~140 (process measured 150 median; it never serves there) | done | same stage | landing, at once |
| MCP: idle stdio front releases the gateway of a session that only listed, read or searched | ~200 per such gateway (measured 198-750) | done; real run `fleet-native-mcp-idle-real-run.py` still needed (it builds) | `~/.local/share/semio/mcp-idle-release-stage` (replaces `mcp-idle-stage`, which never landed and has no `stage.json`) | landing, next session |
| Leftover MCP gateways of dead clients | 0 now | none | `mcp-leftover-stage` is landed; no provably orphaned gateway found in the records | landed |
| Waiting wrapper processes: a `repo` command that runs its work in a child keeps a parent bun of 128-156 (measured, m18: `cache gc`, `test-file`, two tool jobs) | ~130 per running command, not idle | 1-2 days, front door | not staged | landing |
| Long-lived `repo capacity run` wrapper grows: m18, 66 h old, 463 + 56 + 22 (measured) for a declared 128 MB (see below); a fresh one is about 25 | ~450 on such a machine | find the growth first (half a day) | not staged | landing |
| Warden grows with age: 92 after 49 min, ~200 after 89-122 h (measured, m13, m20) | ~100 after days | half a day: planned handover when idle and above a limit | not staged (safety process; booking files belong to another agent) | landing, at once |
| One process for several sidecar roles | 100-150 (shared imports only: bare bun 8, roles 38-90 at import) | large; loses restart isolation | not proposed | |
| Pool supervisor on demand | ~0 (waves are nearly always listed; 117 measured) | medium | not proposed | |
| Allocator settings (`MIMALLOC_PURGE_DELAY`, `forceRAMSize`) | 0 idle (14 MB in every variant); busy 50 to 19-32 in a small experiment | small, unproven | not proposed | |
| Old sealed `fleet-upload` uploaders | ~58 each for at most 15 min | none | they end by themselves | |
| Compile-health "leftovers" | 0 | none | the extra 23 MB processes are launchers | |

## The 66 h old `repo capacity run` on g1-m18

* **What it runs:** `repo capacity run --memory=128 -- /usr/bin/python3 .../🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M18-READINESS/🛡️hold-recovery.py` (the path is cut in the census; the script name is the python child's). The script keeps a directory handle on every round of `.cache/f/lost`, so recovery data of that machine is held, and prints a count every 30 s until SIGINT or SIGTERM. Its ticket (opened 2026-12-20 by an agent session of the dev, title "Restore Fleet Worker G1 M18 Readiness") is still open.
* **Grant:** yes, one: operation `command`, batch, 128 MB declared, 476 MB booked and observed, age 239279 s, owner alive (grant record of 21:59).
* **Progress:** the tree is alive (python 8 MB, wrapper chain 57 + 19 + 466). The implementation process used 16807 CPU seconds in 239285 s (7 % of a core), the outer `bun` 94 s. **Not measured:** CPU progress over a minute and the last output line: the read-only probe `memory-capacity-run-probe.test.ts` was declined by g1-m18 (no memory headroom, then queue timeout), and the mesh `listing` verb answers `protected` for `.cache/f/runs` and `.cache/f/lost`.
* **Verdict:** a deliberate running command with a living owner, not a grant with nothing behind it. Nothing was ended or changed. The dev or the ticket's owner decides whether the hold is still needed; ending it frees about 540 MB on g1-m18. The defect on our side is the wrapper: about 520 MB to supervise an 8 MB script.

## Build-agent tree: why 698 on m20 and 1852 on m18

It is running work, not growth since start. m20 had no managed work. On m18 the tree held a `repo cache gc` chain (138 + 68 + 20 + 128 + 240, about 600) and two `test-file` runs (about 450). Idle medians from 8-12 machines: ready 268, agent 192, health 158, graph 150, pool 117, spool 105, launchers 23 each.

Only health grows slowly (about 160 at 1 h, 176-201 after 16-22 h); the rest stage ends that. The agent of m13 (271) and ready of m13 (415) were busy.

**Restarted at 1.2 to 2.1 GB (g1-m07):** these are owner-pool children of the project planning, recycled above `recycleMegabytes` 1200 after a single owner (logs: 1234, 1371, 1751 MB, 23-89 s old). One large owner needs that much; no leak, and not idle memory. Admission sizes the first child with `childMegabytesDefault` 800, so it books too little.

## Our bun jobs without fleet work

* m18: the old `capacity run` above (parent 1, a ticket script run with `/usr/bin/python3`; full path not in the records) and a raster playground dev server with its `dependencies ensure` (221 + 156 + 71 + 64, started from a Claude session). Both belong to someone else; not touched.
* m08: four `generate` MCP gateways (`.🧬semio/🔗space/os-mcp`), 176-626 MB.
* Compile-health already yields to fleet jobs ("machine is busy, N jobs wait") but kept its 160 MB while doing so; the rest stage releases it.
* My stages touch only sidecar files (launcher, schema, health, agent supervisor, graph, adoption). No booking, capacity or warden file, so no overlap with the memory-judging work.

## Replica daemon (Rust, owner of the engine)

For whoever takes it; not started, and I edited nothing in the engine. The session "Fleet: publish changes as complete logical groups" cannot take it (its engine stage is for change groups only; a proposal for a separate session is open). **Order:** land `change-groups-engine-stage` first (it edits publisher, holds, follower sets, engine-sets and engine tests), then base the memory stage on the result. All per-structure figures are estimates from type layout; source `notes-replica-memory-2026-12-23.md` (ticket 26/09/05 RASTER-PLUGIN-END-TO-END).

| Part | MB |
| --- | --- |
| `files` map / `manifest` map (1.31 M rows, 793,685 deletes, 711,734 of them old `.git/objects`) | ~390 / ~410 |
| Save: row copy / tables and checkpoint parts (`state.ckp` 269 MB on disk) | ~370 / 300-600, temporary |
| Journal index per publish round / `twin_index` / `verdicts` | ~200 / ~150 / ~100 |
| Freed blocks still counted | 500-800 |

Gains per machine, both ways (all estimates). *Footprint* is what `top`, `footprint` and the warden count. *Uncompressed* is the part that sits uncompressed in RAM: 14-18 % of the daemon (measured on m18 only: 482 of 3532 and 629 of 3527 MB; the rest is compressed or swapped). The compressor of m18 held 5480 MB of pages in 3651 MB, so physical RAM freed is about 0.7 x footprint, not only the uncompressed column. Save copies are fresh pages, so their uncompressed share at the moment of a save is higher than shown.

| Step | Footprint, steady | Footprint, at a save (peak) | Uncompressed, steady | Effort | Needs |
| --- | --- | --- | --- | --- | --- |
| 1 Do not load rows of deleted loose objects (patch exists) | ~350 | ~700 | ~60 | hours: apply, compile, test | binary |
| 2 Columnar tables as live state, checkpoint without row copy | ~500 (maps ~800 to 300-400) | ~1500 | ~90 | days: engine rewrite | binary |
| 3 Journal index kept across rounds | 0 (costs 100-150) | ~200 per publish round | 0 | claimed by `fleet-recovery` | binary |
| 4 `twin_index` and `verdicts` keyed by path id | ~200 | ~200 | ~35 | 1 day, after 2 | binary |

Steps 1 and 2 overlap (fewer rows also shrink the maps), so the sum is smaller than the column total. Expected after 1, 2 and 4: well below 1 GB footprint, from 2.3-3.5 GB; a target, not a result.

Build order, directly after `change-groups-engine-stage` has landed: (1) `repo land checkout` a new stage with the files below, based on the landed engine; (2) step 1 alone: re-apply the patch, add the shared cases and both twins, compile `semio-framework-replica-engine-persist`, run its tests, the engine scenarios (search them for a delete row expected after a reopen) and the TypeScript test; (3) land and release a sealed binary; (4) on one Mac compare `footprint` and the row count of `state.ckp` before and after, over 20 samples a minute apart (the daemon swings by 1.5 GB); (5) only then start step 2, as its own stage.

Files, below `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/`:

| Step | Files | Description |
| --- | --- | --- |
| 1 spent delete rows | `💽️engine-persist/🦀️.rs`, TypeScript twin `🟦️.ts` (`expireSpentObjectsV1`), shared cases `💽️engine-persist/🧪️tests/🔣️.json`, oracle `🐍️.py`, `⚙️engine/🌿️stage/🦀️.rs:148` (must not add the rows again) | At load, drop a row when register and manifest both hold the same delete, the path is below `.git/objects/` and the queue does not hold it. Patch `replica-spent-object-rows-2026-12-23.patch` in that ticket (not compiled; made on the tree of 19:09, so re-check it). Keep only one of it and the unwired `🪦️expiry` module (`replica-engine-plan-2026-12-23.md`). Open: a replayed old put is no longer refused by a tombstone; argued harmless because objects are named by content, not tested. |
| 2 columnar live state | `⚙️engine/🦀️.rs:53-54` (`files`, `manifest`), `⚙️engine/💽️persist/🦀️.rs:21-24`, `💽️engine-persist/🦀️.rs:101-129` | Keep the columnar tables as the live state and write the checkpoint from them without copying all rows. |
| 3 journal index | `📜️engine-history/🦀️.rs:56-68` | Keep the index across rounds, read appended bytes only. |
| 4 path ids | `🛬️engine-follow/🦀️.rs:603-609` (`twin_index`), `⚙️engine/🦀️.rs:153` (`verdicts`) | Key by path id; follows from step 2. |

A restart frees well below 1 GB and not for long.

## Verification

* Not run yet: type check and tests of both stages. `repo land .../cache-hits/stage-evening` has been running for more than two hours, and the hub rule forbids both meanwhile.
* Done: the changed files of the health stage parse; the Python oracle answers the eight fixture rows.
* Commands, once no landing runs (quick check first, then tests):
  * `bun "<ticket>/offload-saturation-quick-check.ts" ~/.local/share/semio/health-rest-stage`
  * `repo stage test ~/.local/share/semio/health-rest-stage --language=en -- <sidecar>/🧪️tests/{💤️rest,🔁️restart,🫱️launcher-handover,🕸️graph,🔌️roles-off}/🟦️.ts <sidecar>/🕸️graph/📥️adoption/🧪️tests/🟦️.ts`
  * the same two commands for `mcp-idle-release-stage` with `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🛌️idle/🧪️tests/🟦️.test.ts`

Trade-off of the graph rest: the role starts for a few seconds every 95 s (about 90 MB while it loads). It stays for further rounds while an attempted adoption cools down.

Scripts: `worker-memory-cuts-import-probe.ts` (import footprint per role).

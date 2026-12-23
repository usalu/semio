# 🗄️ Store audit: what can grow without end (hub, 2026-12-23, 18:47 to 19:30)

Read-only. Nothing was changed, deleted, built or collected.

## Results first
1. **The fleet store's snapshots are the largest and fastest store on the hub: 38 GB, about 3.7 GB per day.** 122 files of about 340 MB. Each origin keeps 14 days (`🗺️topology/🔣️.json:12`), so about 20 origins can reach roughly 95 GB. The hub had 40 GiB free at 19:00.
2. **The nightly blob reclaim on the hub crashes.** `semio-fleet-compact.log` ends in `ENOTDIR … scandir '…/v1/deletes/._g1-m07'` (8 occurrences, launchd last exit 1). macOS left 17 `._*` files in `deletes/`, and `names()` only tolerates "missing" (`🗑️ledger/🟦️.ts:48,69-72`). The last fleet compaction on record (`v1/compaction.json`), which would keep only 2 snapshots (`🧮️operations/🟦️.ts:283`), is from 12-13.
3. **Sidecar processes on the hub run old native code.** Their `PATH` puts `repo` generation `41db3ec7` (21 Dec) before the current `f13dd8e5`, with `SEMIO_REPO_SELF_REINSTALL=off`. Details below.
4. **No collector found for:** `.cache/f/closure-content` (5.6 GB, 1.9 GB on 12-23), `v1/fleet/install/blobs` (17 GB), the relay log (about 250 MB per day), `~/.local/share/semio` stage folders, `held-stale.jsonl`, and temp folders whose name does not start with `semio-`.
5. **Most age bounds run only from `repo cache gc` or under disk pressure.** The 5-minute disk watermark is created only on workers: on the hub `runReady` returns first (`🚦️ready/🟦️.ts:2544` before `:2555`).
6. **Spotlight could not be inspected.** `mdfind` answers 0 for every folder here, `/Applications` included, and the index is not readable without root. What it indexes is inferred, not measured.
7. **Run records are bounded but busy:** 25,590 folders, 19,528 created on 12-22.

## How to read the numbers
- Sizes are allocated bytes from a walk; "+" means the walk hit its time budget (lower bound).
- Growth is bytes born per day, or the last 24 h. APFS clones keep the old birth time and share blocks, so sizes can overstate real use and growth can be off.
- "Workers" means the code path, read from source. No worker was measured. Workers run a `repo` binary of 21 Dec, so TypeScript reaches them and Rust does not.

## Stores, ordered by size x growth

Paths: `store` = `/Users/Shared/semio-store/v1` (hub only; workers write into it), `M` = `🧰️framework/🛍️products/🦑️repo/🔨️modules`, `B` = the `Bounds` block of `M/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🧬️schema/🔣️.json` (lines 24-40).

| # | store | size | per day | bound in code | who enforces; runs on workers? |
|---|---|---|---|---|---|
| 1 | `store/snapshots` | 38.4 GB | 3.3 to 5.5 GB | 14 days per origin (`M/🤝️shared-worktree/🔁️replica/🧮️operations/🟦️.ts:227`); global keep 2 (`:283`) | nightly `compact` agent for its own origin; fleet compaction on the group server. No recorded success since 12-13 |
| 2 | `store/fleet/install/blobs` | 17.1 GB | 0.4 to 5.6 GB (avg about 2.5) | none found (`M/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/📦️install/🟦️.ts` removes only temporaries) | nobody; hub store |
| 3 | `~/.cache/semio/cas` | 38.1 GB (its `usage.json`) | heavy churn (27 GB born in 3 days) | capped, about 51 to 64 GB | `cas-lru` and background collector; bounded |
| 4 | `.cache/f/runs` | 5.8 GB, 25,590 runs | 2.8 GB | 3 d, failed 14 d, keep 32, 8 GiB (`B:36`) | `repo cache gc` / pressure (TS, on workers). Records with `ticket` are never removed (`🔌️real/🟦️.ts:114`); 0 such today |
| 5 | `.cache/f/closure-content` | 5.6 GB, 4,949 files | 0.5 to 1.9 GB | none (`M/📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs:918-950`) | nobody; grows on workers too |
| 6 | `/private/tmp` (agent scratch included) | 13 GB+ | about 0.1 to 0.9 GB | none of ours | macOS periodic cleanup only |
| 7 | `.cache/b` images and `r`, `p`, `d`, `t` | over 20 GB | `r` 4.5 GB last 24 h | ledger budgets | `repo cache gc` and pressure; on workers. Bounded, partly walked only |
| 8 | `store/blobs` | 6.1 GB+ | about 0.35 GB | unreferenced and older than 14 d | the crashing job (finding 2) |
| 9 | `~/.local/share/semio` stage and evidence folders | about 9 GB+ (`round11` 2.9, `next-install` 2.4, `pack-starve` 1.2) | about 0.5 GB+ | none | agents, by hand |
| 10 | `$TMPDIR` | 2.5 GB+, 9,759 entries, 9,083 not `semio-` | 0.66 GB | `semio-` directories only: 1 h with dead pid, else 7 d (`B:30`) | disk recovery; on workers. Test names (`daemon-a`, `update-worktree`, `daemon-store`) are outside it |
| 11 | `~/.l` overlays (incl. 2 images) | 6.7 GB+ | about 0.2 GB | land overlays 3 d, keep 2 (`B:35`); `overlays` class 6 h | TS on workers. Unsafe old-code state: `disk-and-hub-load-2026-12-22.md` |
| 12 | `store/bootstrap` | 1.9 GB+ | 0.25 to 0.4 GB | not checked | not determined |
| 13 | `host-capacity/stop-requests` (`~/Library/Caches/semio`) | 0.6 GB, 145,666 files | 0.5 GB, 118,082 files | 24 h, pruned only by the TS writer (`🏃️process/🎛️owned-execution/🪦️death-note/🟦️.ts:94`) | TS `recordKillV1` reads the whole folder on every call; the Rust writer (`🪓️termination/🧾️kill-record/🦀️.rs:55`) never prunes |
| 14 | `store/fleet/fetch` | 2.3 GB | not measured | none found | hub store |
| 15 | `store/native` | 1.2 GB | about 0.2 GB | not checked | not determined |
| 16 | `store/origins` (the fleet journal) | 0.98 GB | 0.04 GB | own segments 14 d (`operations/🟦️.ts:215-226`) | each machine's nightly job; on workers |
| 17 | `.cache/f/k` code snapshots | 0.55 GB, 36,459 files | 0.3 GB | keep 2, `.tmp-` older than 1 h (`🛡️resilience/🟦️.ts:194-204`) | 5 sealed and 7 `.tmp-` dirs present, oldest from 12-19, so it is not running here |
| 18 | `.cache/f/owner-pool-*` | 0.53 GB | 0.1 to 0.2 GB | waves 24 h, keep 8; closures and presence none found | `repo cache gc` |
| 19 | `~/Library/Logs/semio-fleet-relay.log` | 0.21 GB (was 7.4 GB on 12-22) | about 0.25 GB | none: not in the rotation lists (`🗺️topology/🟦️.ts:354`, `🔁️replica/🟦️.ts:4407`) | nobody; group server only |
| 20 | `~/Library/Caches/semio/{typecheck,repo}` | 0.55 + 1.08 GB | 0.2 GB (typecheck) | not checked | not determined |
| 21 | `.cache/f/held-stale.jsonl` | 76 MB | small | none (`⚙️engine/🧾️held/🦀️.rs:10`) | nobody; every replica |
| 22 | `~/Library/Application Support/semio` | 0.4 GB (`fleet/entry` 0.2, `mesh` 0.1) | 0.08 GB | not checked; `ensure.log` 0.3 MB | not determined |
| 23 | `store/deletes` (replica delete rows) | 5 MB, 1,069 files | under 1 MB | 24 h (`ledger/🧬️schema`), pruned at the end of blob reclaim | blocked by finding 2 |
| 24 | `.cache/f/state.ckp` + `.prev` | 2 x 270 MB | not measured | 2 copies; content bound not checked | replica daemon |
| 25 | logs: replica 16 MiB x 3; compact, cache, `replica-manual` 28 MB; `cas/guard-collections.jsonl` + `.1`; `.cache/f/host-log` 1 MB; warden `alarms.jsonl` 0.6 MB; metric rings 27 MB | under 0.2 GB | small | replica log `🥾️entry/🟨️.mjs:34`; compact, cache, manual none found | rotation runs in the boot entry |

Also: `.cache/f/{sa,remote-cache-client,remote-execution,lost,mr}` 0.15 to 0.33 GB each, slow (`lost` 30 d, keep 16, `B`). Full checkouts in the home (`~/.ff`, `.ffbase`, `.ffab`, `.ffm`, `.sv`, `.sx`) are hand-made, unbounded and not re-measured.

## `.cache/f/k` nesting: confirmed, but small
`.cache/f/k/.tmp-*/files/.cache/f/k/…` exists in at least 4 unfinished dirs (one holds a nested `6e1b5cfa66e2`, 564 KB in all). The seal's file list contains paths below `.cache/f/k`, and `install` copies them as given (`🔁️replica/🛟️supervisor/🟦️.ts:236-252`). Why a seal lists such paths is not determined. The other `.tmp-` dirs are 14 to 60 MB.

## Attached disk images
3 of ours, all with a live backing file: `~/.l/3f08/x/p/fixed.dmg` (43 MB allocated), `~/.l/3f08/x/p-16c1dec9/fixed.dmg` (5.0 GB), `.cache/b/g/fixed.dmg` (2.3 GB). The other 2 are Apple simulator runtimes. `mdutil` reports indexing disabled on our mounted volumes.

## Spotlight (`mds_stores` 16 GB at 19:00, 13 GB earlier)
- Not measurable here (finding 6). The index for `/System/Volumes/Data` is enabled.
- By Spotlight's usual rules, dot folders (`.cache`, `.l`, `.local`, `.🧬semio`) and system temp folders are not indexed. The clear candidate of ours is **`/Users/Shared/semio-store`**: visible, over 500,000 files, about 90 GB, constant writes.
- The repo root carries `.metadata_never_index`; as far as I know macOS honours it only at a volume root, so it may do nothing. Visible generated folders in the repo are tiny (`temp` 3 MB; no `target`, `dist` or `🗑️generated` found outside hidden folders at depth 6).
- Without root: a directory name ending `.noindex` or starting with a dot is excluded. Unverified on this macOS; test with `mdfind` from a normal Terminal before renaming the store, whose path is also the NFS export.

## Hub processes running old native code (19:00)
"Old" = not the current generation `f13dd8e5` (22 Dec 08:12).

| pid | binary | built | what |
|---|---|---|---|
| 47280 | `~/Library/Application Support/semio/fleet/entry/native/repo` | 21 Dec 06:37 | **replica daemon**, up 1 day 3 h |
| 12001 | generation `41db3ec7` | 21 Dec 06:32 | `repo cache gc --reclaim=17774343577`, started by the cache sidecar (90101) |
| 39219 | generation `41db3ec7` | 21 Dec 06:32 | `repo cache gc --idle`, started by the agent sidecar (14970); may have ended |
| 48455 | `.cache/b/t/m/repo-watch/…/semio-repo-watch` | 18 Dec | repo watch |

Current generation: dashboard daemon 44286, `repo mcp` (35471, 43126, 53784, 53967, 54252, 54533, 54956), land 11292, cargo and stage runs. That generation is itself older than many `.rs` files by modification time (replication can touch times, so this is not proof of changed content).

## Recommended TypeScript fixes, in order of effect
1. **Unblock compaction** (`🧯️delete-breaker/🗑️ledger/🟦️.ts`): iterate only directory entries in `listDeleteBatchesV1` and `pruneDeleteBatchesV1`, skipping `._*`; let `🗜️compaction` remove AppleDouble litter below `deletes/` too. Test with a `._g1-m07` file in `deletes/`. This restores blob reclaim and the keep-2 snapshot pruning.
2. **Bound snapshots by count** (`🧮️operations/🟦️.ts:227`): keep the newest 2 per origin whatever their age. The nightly job should write a snapshot only when the newest one is stale, not one per machine per night. This takes 38 GB to under 2 GB once the global keep 2 runs.
3. **Collect `fleet/install/blobs` and `fleet/fetch`**: keep what the newest install records name, remove the rest after a grace period.
4. **Fix the sidecar `PATH`**: resolve `repo` through `current.json` at each spawn instead of prepending the generation the role started with.
5. **Add `closure-content` to the disk-recovery writers** (age plus byte cap, unreferenced first).
6. **Run the age bounds on a timer on every machine, hub included**, not only under pressure; include `runs`, `.cache/f/k` and temp folders.
7. **Kill records**: prune in buckets (at most once a minute, not per write) and cap the count. Then find what stopped 118,000 processes on 12-23.
8. **One temp prefix**: make test helpers create `semio-<tag>-<pid>-…` so the existing bound covers them.
9. **Rotate the relay, compact and cache logs** with `rotateLogV1`.
10. **Cap `held-stale.jsonl`** and `owner-pool-closures`/`presence`; give stage folders under `~/.local/share/semio` an owner and an age report.

## Not checked
Worker disks; `store/bootstrap` and `store/native` retention; whether `repo cache gc --idle` runs the machine bounds; Linux and Windows store paths.

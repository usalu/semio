ready to land: /Users/ueli/semio-wave-sp/1203/TR/stage
# TR: landing throughput (12/03 17:10)

## Where the time goes (measured from the logs and overlay birth/marker times)
| Land | Build of the scratch overlay | Whole land | Load |
|---|---|---|---|
| L13 08:07 | 2 min 18 s | 7 min | low |
| W1 15:06 | 8 min 53 s | 24 min | ~70 |
| U1 14:31 | 27 min 40 s | 35 min | ~75 |
| U2 14:40 | 46 min 17 s (throttled) | 49 min + gates | 60-85 |
| TR boot (own, cold) | 11 min 41 s | - | 50-128 |
Gates after the build: debug-lines/dangling/limits < 1 s, typecheck ~1 min (plus capacity waits up to 20 min), the declared test files 1-15 min. So at load the BUILD is 40-90 % of a land.
Two causes, found by watching the build (a `cp -cR` child) of a second, WARM build:
1. The overlay folder is named after the stage lane (`o/3f08/<lane>`), so every new stage ID starts cold. The existing `overlay.retain` warm path (marker, `landUpdateTreeV1`) never gets used by the train.
2. Even a warm build deletes every non-kept top folder and re-clones the Rust root `✏️s` from live (all small members, ~100k files) on every run, unless Rust files are staged. A warm rebuild without the fix took 596 s (cold 701 s).

## Stage (13 files, ready to land)
- NEW `🪟️overlay/🎰️slots` (schema-first policy `{count:2,prefix:"warm"}`, schema, en/de busy text reused, emoji docstrings): every landing, whatever its lane, takes one of two warm overlays `warm-0|1` (free+warm preferred, dead-pid lock taken over, fresh pidless lock treated as busy, pool full = `overlay.busy`). `🧭️flow` calls it instead of the per-lane `takeOverlayV1`. Count 2 = the runner's cap. Tests 4 (independent Python brute force over 64 free/busy/warm/cold combinations).
- `🪟️overlay/🟦️.ts`: new `landLinkRustRootV1` and a `refresh` set in `landLinkWorkspaceV1`: in a warm build the unstaged Rust root is kept and brought up to date in place (heavy members linked, small members `landUpdateTreeV1`, vanished members removed). Cold builds and the snapshot callers behave as before. Tests 2 (`🦀️rust-root`, python tree digest oracle vs a fresh build, unchanged files keep their inode).
- Existing land suite (76 tests, 2 files incl. real gates) passes in the overlay: 0 fail.

## Measured before / after (own overlay, load 50-60)
| Build | Seconds |
|---|---|
| cold clone (today, every new lane) | 701 |
| warm, before fix (✏️s recloned) | 596 |
| warm, after fix | 228 |
Remaining 228 s are sequential `lstat` walks of 🧰️framework + ✏️s (~100 s each at this load; a bare `find` over 96k entries took 78 s at load 99). L14 (queued) brings the change journal (`connectChangeJournalV1`): wiring the land build to its rows (follow-up after L14 lands) removes the walk (L14 measured warm sync 9-12 s). L13/L14 stage-run files are untouched by this stage (no overlap), so it stacks without a rebase.
Expected effect once landed and seeded: build 10-45 min -> 2-4 min per land; each land loses one clone of 172k files (and its removal, ~100k fs events).
One-time seeding (coordinator): after U3 ends, `mv ~/.l-H403/o/3f08/U3 ~/.l-H403/o/3f08/warm-0` and `mv ~/.l-H403/o/3f08/U2 ~/.l-H403/o/3f08/warm-1` (both carry the `.land-overlay` marker and the checkout record sits beside them); otherwise the first two lands each clone once.

## Batched landing (runner side, `repo land batch` already exists)
`repo land batch --rebase <dir>...` is complete (cumulative overlay, one gate cycle, `landBlameV1` names the culprit, halving bisect, red stage left out, the rest lands; max 32 stages, 12 runs) but the train never used it (0 batch lines in train.log). Ticket scripts (new, nothing edited in place): `T/🧰️scripts/H403/runq2.sh`, `pick-batch.py`, `land-batch.sh`, `batch-end.py`, `selftest-batch.py` (passes: pick vs brute-force oracle, result mapping).
- `pick-batch.py`: up to `BATCH_MAX` (default 6) ready queue lines (all `after` ids landed), file-disjoint from every running land and from each other; ids in `solo.txt` go alone.
- `land-batch.sh`: one START/END pair per batch (so `slots.sh` counts stay right), `--json` result in `land-<B>.json`. `batch-end.py` writes per-stage `DONE <id> rc=0|1` lines (dependency greps must accept `END|DONE`; pick-batch does) and `land-<id>.txt`; stages left for the batch's sake (overlap, limit, budget, order, dependency) go back to the queue, `bound-tests` back marked solo, red/stale/invalid are `DONE rc=1`.
- Not run end to end (a real batch would land live files); the plan, blame and bisect logic is the existing, tested `🧺️batch` module.
- Switch (coordinator): do NOT touch runner pid 9717 while a land runs (running lands are detached children and survive). When `grep -c START train.log` equals `grep -c END train.log`: `kill 9717`, then `cd T/🧰️scripts/H403 && nohup ./runq2.sh >/dev/null 2>&1 & disown`. `BATCH_MAX=1` gives the old behaviour. Do it after TR lands, so batch members also use the warm slots.

## U2 (pid 77923)
It was not a hang. U2 started 14:40:35; its overlay marker (build finished) is 15:26:57: 46 min for a build that takes 9 min at that load, because `taskpolicy -b` (14:57) put the process and its `cp -cR` children in background QoS, which throttles CPU and disk I/O (0:41 CPU in 85 min). After the build it reached the gates: log shows debug-lines, dangling-imports, limits passed and "typecheck ... admitted exec" at 16:04:54, i.e. after the throttle was lifted; U2 then LANDED 16:29:29. The coordinator saw the last log line ("Building the scratch overlay") because later lines only appear when the gates start. Residual: the typecheck child (pid 83143) still ran at nice 20 (inherited, `taskpolicy` removal does not renice); a nice value can only be lowered by root, so a throttle must never be applied to a land tree.

## Not done / honest limits
- Land check not run (rule); proof: slots 4 + rust-root 2 tests, land suite 76 pass, stage-restricted tsc shows no error in the touched files (only the missing bun/node type noise of my ad-hoc tsconfig).
- Journal-driven warm sync for lands (follow-up after L14); 2 slots only (policy `count`).
- Overlay `warm-N` keep the compiler's incremental state; they hold ~172k inodes each by design (2 instead of one per lane, 56 today).

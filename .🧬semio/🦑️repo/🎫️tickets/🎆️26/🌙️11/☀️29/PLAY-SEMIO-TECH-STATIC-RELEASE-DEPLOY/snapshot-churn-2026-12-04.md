# Snapshot file churn (fseventsd pressure) - 2026-12-04

Scope: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot` (`snapshotTakeLaneV1`, `snapshotSeedV1`, `refreshLaneV1`, `snapshotPruneV1`).

## Findings

1. Steady state is already incremental. A `repo typecheck --no-importers <one file>` took lane `repo-3`, pin valid, refreshed from the journal: 74 copied + 4 removed (182,634 files in the lane). Receipts of the other lanes: 65-203 copied, 2-8 removed. No full clone on the common path.
2. Full 182k-entry events happen only at lane lifecycle points:
   - new lane of the pool: `donor` clone from `main` (repo-7 receipt: `copied 182478`, 135 s);
   - `lane pin missing or invalid`, `directory-missing`;
   - `history-expired` / `history-unusable` (generation log compacted, a `full` row, a torn/hostile row): `refreshLaneV1` did `rm -rf lane` (182k deletes) then clonefile (182k creates) although the lane directory and its closed physical manifest (`<lane>.manifest.json`, pinned at its last cut) were intact. This is the avoidable path and the one fixed here.
   - Only 1 of 44 rows in `main.changelog.jsonl` is `full`; `changelogKeep` is 500 generations (~5 days at ~100 generations/day), so expiry is rare but each hit costs 2 x 182k events.
3. Lanes: 9 folders under `~/.l/3f08/s` (`main`, `repo`, `repo-2..5,7,8`, `source-bf30dda1`), each 182k files (`~/.l` = 52 GiB logical, clones share blocks). Pool is capped at `storage.maximumLanes=8` and retired at the end of every command (`snapshotPruneV1` + `snapshotPruneOrphansV1`, line ~820) by age (`keepHours=24`), surplus, or disk pressure. Retirement is prompt and correct; lanes idle for 2.5 h are kept deliberately as warm pool members (pids are only used when all 8 are held). Shortening retention would trade a standing footprint (no events) for delete+clone bursts (events), so it was not changed.
4. Smaller lane trees: lanes hold every root the closure reads (`roots`, workspace roots, `rootFiles`); `.used/<lane>` already records the files a run read, but the closure must be one sealed cut shared by all commands, so per-command trimmed trees would multiply clones. Not done; candidate only if `.used` statistics show a stable small working set.
5. Dedicated no-log APFS volume (evaluation only): `.fseventsd/no_log` at a volume root stops logging for that volume. Because `clonefile` works only within one volume, checkout, `~/.l` lanes and `.cache` would all have to live on it (a sparse-bundle/APFS volume in the same container, `diskutil apfs addVolume disk3 APFS Semio -mountpoint ...`). Benefits: zero fseventsd journal growth from clones, deletes and replica writes; no Spotlight (`.metadata_never_index`). Costs: moving the live checkout (path `/Users/ueli/Documents/semio` is embedded in the repo state and replica daemon), container space shared with Data (no quota unless set), Finder/Time Machine/iCloud (`Documents`) behaviour changes, tools that rely on FSEvents (watchers, Spotlight, `repo dashboard` live view, Bun/Vite watch) lose notifications on that volume and must poll. Recommended as a follow-up experiment, with the checkout at e.g. `/Volumes/semio` and a symlink from `~/Documents/semio`; not migrated.

## Change

`snapshotAdvance/⏩️advance/🟦️.ts` `refreshLaneV1`: a lane whose generation history is gone (`history-expired`, `history-unusable`) but whose directory exists and that holds a closed manifest is reconciled by manifest difference (`laneDeltaV1`: paths whose `[hash,link]` differ from the base manifest plus lane-only paths) through the existing incremental copy/remove loop. Unclean paths or overlapping paths (file replaced by directory) still fall back to the whole clone. New lanes (`pin-invalid`, `directory-missing`, `donor`) are unchanged. Expected effect per hit: 2 x 182k file events become 2 x (paths changed since the lane cut).

Tests (`⏩️advance/🧪️tests/🟦️.ts`): the three tests that encoded "cloned whole" now expect reconcile (`whole=false`, no `cloning` callback); new test with language-agnostic `reconcile.vectors.json` asserting copied/removed counts, untouched inode kept, tree equals base, digest equals an independent Python (hashlib) oracle.

## Probe (reproducible)

```
repo typecheck --no-importers "<snapshot/🪟️copy/🟦️.ts>"      # reads Source snapshot line: files, copied, removed
ls ~/.l/*/s | grep -v '\.' | wc -l                              # lanes present
python3 -c "import json;[print(f,json.load(open(f))['copied']) for f in ...receipt.json]"
```

| Measure | Before | After |
|---|---|---|
| typecheck one file, warm lane | 74 copied, 4 removed | same (path unchanged) |
| lanes present under `~/.l/3f08/s` | 9 | 9 (retention unchanged) |
| lane with expired/unusable log | 182k delete + 182k clone | only differing paths (test: 2 copied, 1 removed) |

## Test results

`repo test-file` advance tests: 42 pass, 0 fail; snapshot `🧪️tests` 37 pass; `🔒️lease` tests 18 pass. `repo typecheck --no-importers` on the changed source and test ran after queueing for capacity but the compiler was killed (SIGKILL, memory pressure), so there is no typecheck result; rerun it when the host has room.

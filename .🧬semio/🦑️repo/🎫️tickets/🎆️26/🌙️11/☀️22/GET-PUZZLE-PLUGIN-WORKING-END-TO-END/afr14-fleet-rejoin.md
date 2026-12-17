# afr14 - g1-m04 fleet rejoin (status: PARTIAL, not rejoined)

## Findings
- Retirement record `origins/g1-m04/retired.json` (by g1-server, 2026-12-12 05:41): reason stale-base-write, paused until the stale-base guard (publish level 2); undo = `repo ./🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/📜️script.ts retire g1-m04 --undo`. "publish level 2" and `sw-retire.ts` exist in no file of this (stale) worktree, only the fence of README "Stale views never overwrite newer fleet content" (`fence()`/`caught.level` in `🔁️replica/🟦️.ts`).
- The daemon here ran code 399a58a2... (fleet runs f86747ea...). 562 of 2575 files of its sealed closure and hundreds of files of the replica module differed from the store; the newest installed entry is bootVersionV1=10 vs 42 in the store source. The boot refusal `refused-same-version` was real for the old tree; with the store's source (version 42) the refusal is gone, no bump needed (do not edit bootVersionV1).
- Retired daemon applies nothing, so the tree could not catch up. Undoing the retirement with the old code would republish a 6-day-old tree (the exact incident). Therefore `retire --undo` was NOT run.

## What was done (hand copies, replica rules re-implemented; prefer the tooling afterwards)
- Read-only compare: `afr14-compare.py`, `afr14-module-diff.py`, `afr14-closure-diff.py` (remote = newest snapshot + later journal events).
- Pass 1 (562 closure files) and pass 2 (227 files): remote content written; list `afr14-overwritten.txt`, pre-images in `🗑️generated/afr14-preimages/` (pass 1 from the daemon's sealed copy of 17:48).
- Pass 3 `afr14-add-missing.py`: 2850 missing files added under `🧰️framework/`.
- Pass 4 `afr14-apply3.py` over `🧰️framework/`: 2561 replaced (file equalled git index blob), 179 three-way merged (index blob as base), 5 added, 71 conflicts left untouched (local content kept), 12 untracked-differs left. Result `🗑️generated/afr14-apply3.json`. `repo capacity status` works again.
- Entry installed: `~/.local/share/semio/fleet/entry/boot.mjs` is now bootVersionV1=42. Daemon still runs the old code and is still retired.
- `afr14-restore-local.py`: 54 pass-1 files had local edits (differed from index). 26 re-merged cleanly (local + remote). 28 conflicted: they currently hold the REMOTE content; local versions are in `🗑️generated/afr14-preimages/<path>` and merge-marker files `<path>.conflict` next to them (`🗑️generated/afr14-restore1.json`). Restoring the local pre-images over the live files was blocked by the permission check; needs the user's decision.

## Open
1. 28 + 71 conflicts (listed in the two json files) need a semantic merge; the local edits (host-capacity, native-build admission, unit-cache, nx single-flight, disk-watermark, ...) are intact for the 71, only in pre-images for the 28. The coordinator's per-item OK/restored checklist was not completed.
2. Undo of the retirement, publish after verification, `replica verify`, conflicts, preflight: not done (only after code digest == fleet digest and the tree is consistent).
3. Remote-ahead files outside `🧰️framework/` (`✏️s/`, `🌎️hub`, ...) are still stale; 89k non-ignored local-only paths are mostly replica-refused build output, 820 differ from remote (`🗑️generated/afr14-compare-syncable.json`).
4. Backup of all earlier local-only work: `/home/deck/afl14-local-backup-2026-12-14.tar`.

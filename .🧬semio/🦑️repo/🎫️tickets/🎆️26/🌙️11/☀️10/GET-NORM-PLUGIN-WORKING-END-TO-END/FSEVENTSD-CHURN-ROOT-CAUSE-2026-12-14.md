# fseventsd churn root cause (2026-12-14)

## Method
`fseventsd` had just been restarted (RSS 2.8 MB), so a clean baseline was available. No root: an unprivileged Swift FSEvents stream on `/` (FileEvents) counted events per directory for 90 s, plus `find -mmin` churn counts. The probe was scratch and is deleted.

## Findings
- Total about 4.5k events per 90 s (about 50 per second), nearly all machine-local state, not the worktree.
- Worktree churn is negligible: 1 file in 60 s, 14 files in 10 min (the ticket scratch).
- (a) Source snapshot: written to `~/.lv/o/<hash>/s`. `~/.lv` is a mounted APFS volume with `.fseventsd/no_log`, so it is covered. Reading 189k files and "0 copied" produce no events. Not the cause.
- (b) Replica daemon: its FSEvents stream and state (`.cache/f/{state.wal,boot,health.json,...}`) write a bounded set of paths (about 600 events per 90 s). It has no xattr or utimes loop (grep of the replica module). Moderate, not dominant.
- (c) `.cache/f/runs` holds 6379 run folders (2 GB) on the Data volume, but a folder is written only while its run is live. Not a steady source.
- Dominant source, a touching-unchanged-files loop in the CAS ledger: `~/.cache/semio/cas/v1/l/<256 shards>/base.jsonl` (1537 events per 90 s, 34%). `compactCasShardV1` rewrote every shard's base segment (tmp file, write, rename) on each collector pass, even when the rows were identical (all 256 files are 0 bytes with identical fresh mtimes).
- Second source, closure graph: `.cache/f/closure-graph/c/*.json.br` (599 events per 90 s). `saveClosureGraphV1` ran `utimes` on all 405 existing chunks on every save and rewrote `head.json` even when identical.
- Remaining sources (warden/grants/lock/queue state in `~/Library/Caches/semio/host-capacity`, about 800 events per 90 s) are small state files. They are left alone since they carry real state, but they are the next candidates. `fseventsd` journals every path on the Data volume, and the user-home data volume cannot take `no_log` without root.

## Fix
1. `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/📒️ledger/🟦️.ts`: `compactCasShardV1` writes the base segment only when its content differs.
2. `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🌳️closure-graph/🟨️.mjs`: unchanged chunks are re-stamped only when older than half of `chunkGraceMilliseconds`. `head.json` is replaced only when it differs. The grace semantics are kept: a chunk still named is never reaped, and an unnamed one still expires after the grace time from its last stamp, at most half a grace time late.

## Tests (bun, via `repo test-file`, both pass)
- New `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/📒️ledger/🧪️tests/🤫️idle-compact.test.ts`: an idle compaction leaves the mtime untouched; an emptied live set truncates it.
- Added an idle-save test to `.../🌳️closure-graph/🧪️tests/🟦️.ts` (no `written`, no mtime change); the 9 existing tests still pass.

## Follow-up
Re-run the 90 s probe after the next collector cycle. Expect events to fall by about 40%. Capacity gate untouched.

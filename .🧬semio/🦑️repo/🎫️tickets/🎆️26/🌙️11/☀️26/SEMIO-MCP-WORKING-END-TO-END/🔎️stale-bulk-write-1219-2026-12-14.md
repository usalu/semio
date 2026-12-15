# Stale bulk write 2026-12-14 12:19 (audit)

## Scope
79 files written 12:19:00-12:20:30 under 🧰️framework, ✏️s, 🌎️hub (list: scratchpad win.txt; 7 at 12:19:21-24, ~70 at 12:19:44-45).

## Oracles
- Sealed trees under `~/.lv/o/3f08/s/{main,repo,repo-2,repo-3}`: `repo` (sealed 11:54) is the only complete pre-12:19 copy. `main` follows the live tree (equals live), so it proves nothing. repo-2/3 are sealed after 12:19 (12:33/14:25).
- Replica `lost/` store `.cache/f/lost/<hlc>-<origin>/<path>` keeps every on-disk file a peer put overwrote. Only two entries exist in the window: g1-m12 12:19:21 (budget/opening/reset/maintenance) and g1-server 12:19:23 (document-archive-load.rs, the known HEAD~1 revert; the lost 11:08 copy is the content now live again).
- `.cache/f/held-stale.jsonl`: 12:19:21 g1-m12 held puts (archive-load, staging ingress, staging emit), 12:19:32 g1-m15 held put (schema-document-index shared-worktree.json), all base==head.
- `bun build` of every window .ts file (No matching export / Duplicate key): clean except in-progress commit-witness work (see below) and chromium-bidi env resolution. JSON duplicate-key scan of all window .json: clean.

## Verdict
- ~70 files at 12:19:44-45 are forward work (diff vs the 11:54 seal is additive and consistent with schemas/texts/tests: warden, disk-watermark, resident-servers, cache-gc tool-pins, dev contribution, playground stages, replica older-copy, registry-catalog, native-build storage/recovery, ...). Not stale. They resolve with bun.
- Stale / mixed (older state merged into newer), both from the 12:19:21 g1-m12 put, restored by hand-reconcile (backups in `🗑️generated/flight67-backup/stale-1219/`):
  1. `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🧰️maintenance/🟦️.ts`: m12 copy had the new `repositoryImageCommandRunnerV1` but lost `NativeImageGrowBusyV1` import and the `busy` -> `"held"` catch arm of the grow path (the overwritten 09:55 copy had both). Re-added both, kept all runner edits.
  2. `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧪️tests/🟦️.ts`: m12 copy replaced `requireTestToolV1("python")` with bare `python3` (not cross-platform; HEAD and the 11:54 seal use requireTestToolV1) while carrying the newer churn/retire tests. Restored requireTestToolV1 (import + 2 calls), kept the new tests.
- Not touched: `build/🎚️mode/🦀️profile/📋️constraints/🔣️.json` (generated; drops one `sourcing/Cargo.toml` row that the 11:54 seal had, later seals agree with live), admission/tempfail trio (59/60/73 above: already reconciled by schema dedupe; exports resolve and `tempfailStalledRuns` exists twice in schema as expected).
- Pre-existing, not stale: commit-witness group (browser-bundle action-handoff, store worker actor-reservation) imports `parseBrowserActorOperationStartV1`, `TYPED_OPERATION_LANE_COMMIT_WITNESS`, `decodeWitnessPageAckV1`, ... that neither HEAD, the 11:54 seal nor live `action-handoff`/`wire-turn` export. Untracked in-progress work by another agent (all four seals fail identically).
- Already fixed by others: lanes `🟦️.ts`, tempfail schema, archive-load (+ snapshot `decode_pack_from_source` at 12:05).

## Writer root cause
Puts of retired-then-lifted machines. coordination.md: m15 m14 m12 were lifted via probation at 12:13 (m03 12:15) and re-retired within minutes. On lift, g1-m12 published its old copies with fresh hlcs (12:19:21; the server re-asserted at 12:19:23, m15 12:19:32). Receivers judge "older copy vs edit" by the entry hlc against the local file mtime (`is_older_copy` / `olderCopyV1`: mtime + slack < hlc.ms), so a stale head stamped at publish time beats a newer local file, replaces it, and publishes nothing back. The `lost/` copy exists only for the 12:19:21/23 puts; the later 12:19:44-45 batch is forward work that needed no loss record. The fix is the `olderCopyVerdictV1`/`older_copy_verdict` (known applied mtime) change in flight 83 (tiers 12:34, materialise/engine-follow 12:19:44, tests/fixtures older-copy): confirm it also rejects a put whose base equals the receiver head when the put content is not newer (held-stale rows have base==head).

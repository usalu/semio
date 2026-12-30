# ⚔️ Why older versions replaced newer local edits (g1-m03)

Times are UTC (local = UTC+1). Read-only investigation; nothing was built, run or restarted. Fix: `older-version-wins.patch` (not applied, `git apply --check` passes).

## Now: the running daemon is still overwriting

PID 67033 (started 01:47) logged "not a sealed one" at 01:48:00. It receives only, so every inbound put replaces a differing local file. `🏃️process/🏗️build/📜️run-record/🦀️.rs` was restored about 02:43 and replaced again at 02:46:59 by g1-m01 (copy: `.cache/f/lost/1797907592215-8eaf97b66415`). 219 restored files still hold their restored bytes, 1 does not.

## Will the restored files win after a restart?

Yes, if the three conditions below hold. Confidence about 85 %: from code reading, not executed against the live state.

Why they win (`🔄️engine-refresh/📮️publish`): the register row of a replaced path is the applied head, so the publish carries base = head; the restored bytes were never published (38 of 40 sampled blobs are not in the store), so the blind-put, replay and old-file rules do not fire; the mtime is the restore time, later than every head, so the stale-base rule does not fire (0 of 228); no held conflict is open on them.

Conditions:
1. The seal check of the new start succeeds. It failed in 3 of the last 9 starts. If it fails, the daemon is receive-only again.
2. No `.cache/f/boot/rebaseline.json` appears (absent now). With one ordered by anything but `lift`/`join`, every file older than the marker is set back, restored ones included.
3. No inbound put arrives before publishing does. In a sealed daemon it would be merged or held, not overwritten.

Safe order (all the user's decision): `repo replica sync --off` now (stops the applying) → restart → check the log has no "not a sealed one" after the new start and that no marker exists → `repo replica sync --on` → check again for the marker. Check `entry/native/repo.digest` is still `e13d499a7060`: a binary built from the uncommitted seal code starts with `unsealed = true` until its thread answers, which with today's engine is a receive-only window at every start.

## Causes

### Common mechanism (proven, code)
`🔄️engine-refresh/🛬️follow`: `receive_only = own_retired() || rebaseline_active() || unsealed`. `🛬️engine-follow::put` passes `stale_tree = receive_only && !edited_after_rebaseline` to `replaces_local`; `base_guard_verdict` answers `SetBack`, `incoming_fate` answers `lost-apply`, the local bytes go to `lost/` and the head is written. `merge_local` sits only in the `merge-or-hold` branch, so no merge, no hold, no conflict record. An unpublished edit has no HLC of its own, and the winner's HLC is never compared with the file time. `remove` and the rebaseline compare and sweep do the same.

`edited_after_marker` without a marker keeps a file only if the head is still the row's HLC. An inbound put is a new head, so in an unsealed daemon every local edit is set back.

### 2026-12-21 23:20 onwards: unsealed daemon (proven)
Daemon start 23:19:38 logs "not a sealed one"; again 01:48:00. Sample of the 19 replacements at 23:20–23:22: 16 of 19 replaced contents were never in the store, which only the stale-tree branch can replace.

### 2026-12-21 13:06–13:32: also receive-only (proven by elimination), marker writer unknown
- Replaced contents absent from the store: 38 of 40 sampled (13:28–13:32), 17 of 19 (13:05–13:19). Without receive-only, `replaces_local` cannot replace such bytes. The publish-side restores can, but they log to `lost/stale-writes.jsonl`: 18 of 260 paths.
- The 07:56 and 08:01 starts logged no seal refusal and the origin was not retired, which leaves `rebaseline_active()` (inferred).
- Sync was off 08:01–13:06. The first publish at 13:32:13 reports 1 571 367 ms of waiting, which is the time since 13:06:02.
- Who wrote the marker is unknown. Candidates: register-lag guard, boot `boot-hydrate`, `newer-code`, a directed restart. None leaves a line in the replica log and the lift deletes the file.
- Old winners: the newer local content had never been published. 34 of 163 paths of 13:05–13:19 had `held-back` rows of 20 December against g1-m04. Why the publish did not go out then is not established.

### Latent: stored counts as published (proven in code, not seen firing)
`holds_published_bytes` also accepts any blob in the store. A publish stores the blob before it decides about the event, so a held-back edit could be replaced without a merge by a healthy daemon.

## Should an unsealed daemon hold inbound changes for edited paths?
Yes. Today it does the opposite: "may not publish" is treated as "my tree is stale". With the patch it follows like any replica: untouched files take the head, edited files are merged when clean and otherwise kept.

## Fix (patch)
- `unsealed` no longer implies receive-only; it still blocks publishing, reassertions and breach records.
- An automatic order (`guard`, `boot-hydrate`, `newer-code`; schema `AutomaticOrderPolicy`) never sets back or sweeps bytes no event carries. `lift`, `join` and named operator orders behave as before.
- Published means an event of the path carries the bytes; a blob alone proves nothing.
- TypeScript twin of the last two.
- Tests: `rebaselineDiscards` vectors (Rust and TypeScript, ajv validates schema and fixture), new `🛡️unpublished-edits.json` played by the Rust engine, two existing tests (register-lag, unsealed) changed to the new behaviour.

## Unverified
- No Rust compiled or run (cargo on hold); no TypeScript test run. Checked: patched Rust parses, TypeScript transpiles, fixture validates against the schema, the 8 new vectors match.
- Store samples, not all replaced files.
- Other tests may rely on blob-only "published" or on a guard order setting back unpublished files (notably `boot-hydrate` TypeScript tests). The TypeScript `🧭️rebaseline.ts` expectation is untested.
- The marker rule keeps an old, never-published, never-committed leftover under a guard order; the publish-side stale-base and replay guards then judge it.

## State of the fix (2026-12-22, 04:15 local)
`older-version-wins.patch` is applied to the tree. TypeScript: `🎣️tiers/🧪️tests/🟦️.ts` 605 passed, `🔁️replica/🧪️tests/🧭️rebaseline.ts` 14 passed. Publishing stays blocked while unsealed, because the publish step asks `publish_ground()`. Rust: neither compiled nor tested. The running daemon is still the old binary; at 04:09 it replaced `Cargo.lock` with the version of g1-m11, which removed the eight console crates.

## Rust tests (2026-12-22, native cargo)
365 passed, 0 failed, 11 ignored in tiers, engine, engine-follow, engine-refresh, native, supervisor and daemon. This covers the seal retry, the direct seal lookup and the overwrite fix. One call of `holds_published_bytes` in `🔄️engine-refresh/📮️publish` had been missed by the patch and is corrected. Not yet part of an installed daemon.

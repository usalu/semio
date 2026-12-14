# Snapshot declared "consistent" while it missed live edits (2026-12-13)

## Evidence
- Run `20261213T054430876Z-28456-yjl6zx`: receipt generation 591, `via:"journal"`, `pending:123`, `consistent:true`, 2 rounds, 57 copied.
- Live `.../🏛️sealed/🟦️.ts` is 38990 bytes (mtime 06:38:25); the lane copy `repo-6` is 37679 bytes (mtime 02:35). The run loaded the stale file, the import failed and the stored generation was used.
- Local origin is `g1-m14` (`.cache/f/machine.json`). Its newest journal entry in `/Volumes/semio-store/v1/origins/g1-m14/segments/000000000126.jsonl` is hlc `1797140216917` (06:36:56). It holds no entry for the sealed files. The daemon was alive (`activity.json` updated 06:49) but published nothing for 12+ minutes. The saved `main.state.json` cursor for g1-m14 sits at the end of that segment, so no cursor jump is involved.

## Root cause
The advance (`📸️snapshot/⏩️advance/🟦️.ts`, `snapshotAdvanceV1`) treated "a journal read brings nothing new" as proof of consistency (`if(!batch.size){consistent=unstable.size===0;break;}`). The journal is only a hint from the replica daemon. It lags or stalls silently (held or unpublished edits, whatever the write kind), and `lagSeconds` is measured from the newest event seen, so a silent journal reports lag 0. The only guard was the full verification every `fullVerifySeconds` (1800 s), so a 30 minute hole was by design. `pending:123` rows are journal events whose content has not arrived yet. They say nothing about edits that were never journaled.

## Fix
- New `snapshotWitnessV1` in `📸️snapshot/🟦️.ts`: a stat-only scan (native fingerprint walker) of the closure against the manifest, naming every path whose live identity differs, whatever any journal said.
- The advance runs it before declaring the cut consistent. Paths it finds are copied or removed in the same rounds and counted as `missed`. A path that keeps churning, or round exhaustion, still gives `consistent:false`.
- Policy `incremental.witnessSeconds` (default 0, so every advance is witnessed). Persistent state gets `witnessedAtMs`.
- Receipt and advance gain `witnessed` and `missed`, so the receipt honestly shows what the journal missed (schema `🧬️schema/🔣️.json` updated).
- Listing (full) advances and peer-shared generations set `witnessed:true,missed:0`.

## Tests
- New test in `⏩️advance/🧪️tests/🟦️.ts`: edit, add and delete files with no journal event. The advance must copy and remove them (`missed:3`, `consistent:true`) and its digest must equal an independent Python SHA-256 oracle. A following idle advance has `missed:0`.
- Three old tests encoded the buggy contract ("unseen until full verification"). They are rewritten to expect the edit to be seen at once.
- Advance suite: 50 pass, 2 fail. The two failures (base-queue wait report, base-readers) concern lock waits and are untouched by this change. In `🧪️tests/🟦️.ts`, 6 tests fail, among them the policy-schema test (`/capture/waitReportSeconds is required`, which comes from a concurrent edit by someone else), not from this change. I ran the suites directly with the provisioned bun because `repo test-file` was broken by a snapshot of the in-flux tree (`rules.pool.variables` undefined).

## Open
- Cost: one stat scan of about 188k files plus a manifest load on every advance. Raise `witnessSeconds` to trade latency for a bounded staleness window.
- The replica daemon stalling its journal for 12+ minutes while alive is its own bug (see `held-stale.jsonl`, `._head.json` in the origin folder) and is not fixed here.
- `repo-6.lane.json.stale-064833` was left untouched.

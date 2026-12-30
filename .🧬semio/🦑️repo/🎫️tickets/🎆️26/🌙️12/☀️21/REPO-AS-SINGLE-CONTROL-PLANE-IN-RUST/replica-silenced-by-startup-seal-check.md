# 🔏️ Replica silenced by the seal check at startup

## Symptom
`g1-m03` published nothing: `.cache/f/unpublished-edits.jsonl` held 8811 rows (`held-back`), status "Latency over the last 0 publications". Remote versions overwrote local edits (`policy.json`, 2026-12-22 00:21) and other machines built without our files.

## Evidence
- `attest.json` of `g1-m03`: `publishGround: "unsealed"`, `queue.incoming: 0`, register and manifest agree (404428 files). No retirement in force, no rebaseline marker.
- The running binary has sha256 `fb1d489bee6b…`. The store seal `v1/bootstrap/code/e13d499a…/sealed.json` (created 2026-12-21 06:32) names exactly this hash. The binary IS sealed.
- The daemon started 2026-12-22 00:17:29, after the seal. The check ran once at startup and answered no.
- `g1-m06`, `g1-m13` and `g1-m18` run the same sealed code and also attest `unsealed`.

## Cause
Known: the daemon asked once at startup, never again, by walking every folder below `v1/bootstrap/code` (635 to 666, only 14 with a seal), and any read or listing error counts as "no".

Disproven: "the store was not readable at that moment". The user restarted the daemon twice around 02:45; the store was readable and the answer was again no (`daemon.unsealed` logged at 01:48:00Z in `~/Library/Logs/semio-fleet-replica.log`, also at 23:19:38Z, two minutes after that start).

Measured: the answer changes from start to start with the same binary and seal. The daemon log shows since 2026-12-21 01:56Z nine starts, three of them "not sealed" (01:56, 23:19, and 01:48 on the 22nd). The first restart by the user (01:46:23Z) passed the check; the second, about 40 s later, replaced that daemon and failed it. The last event this machine published is from 2026-12-21 23:56 local time, so it was silent since the start at 00:17, not since Dec 20.

Suspected, not proven: the listing is read lazily while each entry costs a network read, so the walk lasts 47 s to 2 min and other machines change the folder meanwhile; a listing error ends the walk silently. The seal of the running code was entry 624 of 664. Two Python walks of the same shape found it and did not reproduce the failure.

## Fix
1. `store_holds` reads the one seal named by the digest of the code the binary was built from: one read, no listing, no walk.
2. `🏃️daemon/🔏️seal`: the daemon starts receive-only and asks on a thread; a no, or a reader that died, is asked again after `sealRetryMilliseconds` (60 s). A yes lifts the hold and starts a walk, which publishes the held edits.

## Open
- The fix acts only once a daemon binary containing it is sealed and rolled out, and this machine cannot publish it. Another machine has to receive these edits, or an administrator has to land them.
- About 620 folders below `v1/bootstrap/code` have no `sealed.json`.

## Related loss, repaired
`fleet-status/🖨️render/🦀️.rs` and `fleet-status/🧬️schema/🗜️runtime/🔣️.json` were replaced on 2026-12-21 at 14:28 by older versions, while `📥️readers/📡️live` already used the newer ones. The dashboard daemon, the scheduler, the capacity command and the console gateway therefore could not compile. Both were restored on 12-22 from `.cache/f/lost`; each lost version contained everything of the present one plus the missing parts.

## Extent of the overwrites
Two waves replaced newer uncommitted files on g1-m03 with older versions: 2026-12-21 14:28 (about 260 files) and 2026-12-22 00:21 to 00:23 (after the daemon start at 00:17), plus single files until 03:38. In the first wave most winners came from g1-m04 with clocks of 12-20, although the local files had been modified later. So the replica let an older clock win over later local edits. Why is not yet known; the local edits may never have received a clock of their own. See `overwrite-restoration.md`, `overwritten-files-audit.md` and `overwrite-merge.md`.

# Result snap-x: source-snapshot lane misses directories that exist live

## Symptom

`repo test-file` fails with `Cannot find module '../../📥️inputs/🔏️revision/📦️metadata/🟨️.mjs'`. The directory exists live since 17:28:34 CET, but lane `repo-2` lacks it for about 33 minutes (earlier case: `⚛️replace/`). Runs 16:33Z to 16:41Z all copied 1 to 28 files and still missed it.

## Evidence

- Live tree: all 4 files and 3 directories have mtime 17:28:34, so that is when the content arrived on this machine.
- Journal (`/Users/Shared/semio-store/v1/origins/g1-m15/segments/000000000006.jsonl`, lines 3529 to 3551): the `put` events for those exact paths and sha256 values carry hlc 16:37 to 16:41. The latest one's sha equals the live `🟨️.mjs`. The journal copy on this machine is current (its last hlc is 17:27:23), so the events were read at about 16:40 while the content only landed 47 minutes later.
- Base state: `main.state.json` cursor for `g1-m15` is at the end of segment 6, so the events were consumed long ago. A file whose event is consumed and which is not in the base can only come back through a path the command names, or through a full verification.
- Base manifest / lane manifests: `main`, `repo-2` (gen 82) contain the 4 files. `compile-health` (gen 74, verified 17:30:18, listing walked the tree before 17:28:34), `repo`, `repo-3` to `repo-7` do not. Gen 82 (changelog row 82, 97 paths including the 4 files) is the first generation after `fullVerifySeconds` (1800 s) elapsed: 17:30:18 + 1855 s = 18:01:13. So the only safety net caught it, exactly as the brief suspected.
- latency-s fixes are not involved: `snapshotNamedInSyncV1` only governs the shared-generation shortcut, and the failing dependency (`🟨️.mjs`) is not a named argument.

## Root cause

`snapshotAdvanceV1` keeps an event whose file has not reached the checkout yet in `pending` (the replica journal runs ahead of the content). The row expired after `incremental.pendingSeconds` = 120 s and was deleted by the next advance while the file was still absent. When the content finally landed no new event came (the event was the peer's, already consumed), so nothing referenced the path any more: the base, and with it every lane, missed the file until the next full verification, up to 30 minutes later. The replica lag in the field (47 minutes) is far above 120 s.

Journal-driven advance, lane refresh and generation pinning were all correct; the hole is the pending retention.

## Fix

- `📸️snapshot/🔣️.json`: `incremental.pendingSeconds` 120 -> 7200. An unmaterialized event is now retried (one stat per advance, a hash only when the file exists) for two hours, far beyond observed replica lag. The row is dropped as before as soon as the file matches the event, so the normal case is unchanged; only a file that never arrives costs a stat per advance until expiry. `fullVerifySeconds` stays the independent net for events that never existed.
- No schema change (`pendingSeconds` is an integer with minimum 1).

## Tests

`📸️snapshot/⏩️advance/🧪️tests/🟦️.ts`:
- Existing "pending ... expires after the declared seconds" test: still pending after 121 s, expires after `policy.incremental.pendingSeconds`.
- New: "a peer's journal event that runs far ahead of the replicated content (47 minutes in the field) ..." creates three events for a new nested directory, acquires through a held lane (`h96`) at 3, 10, 25 and 47 minutes (pending stays 3, nothing copied), then writes the files without any new event: lane `h95` receives all three and its digest equals the independent Python oracle.

## Files

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/⏩️advance/🧪️tests/🟦️.ts`

## Verification

`SEMIO_TEST_FILE_OFFLOAD=never SEMIO_LANGUAGE=en repo test-file …/📸️snapshot/⏩️advance/🧪️tests/🟦️.ts`: passed, 46 pass, 0 fail (30 s). The first run failed only my new test, because a full verification (30 min) in the simulated timeline reports `pending:0` from its listing return; the test now asserts the pending count only for journal advances and always asserts the files are absent until they arrive. Runs with offload `auto` kept bouncing between machines (the requeue cap of latency-s is not promoted yet), so offload was disabled for the verification. The run uses the sealed implementation promoted at 16:15 (the policy JSON is read from the lane snapshot, so the change is live in the test). 

Not changed: sealed-implementation promotion (`SEMIO_REPO_SEAL=promote`) is needed for real commands to use the new 7200 s value, as `snapshot/🔣️.json` is read by the sealed tool.

---

# Update (coordinator follow-up): exact pending rows, replica lag cause, promotion

## 1. No TTL: a pending row lives until it resolves

The 7200 s value above only moved the cliff, so it is replaced by an exact rule. `incremental.pendingSeconds` is removed from `📸️snapshot/🔣️.json` and its schema, and `deadlineMs` is gone from the pending row.

A pending row (peer event whose content is not here yet) now ends only when:
- the live file matches the event (`pendingSettledV1`: delete -> path absent; put -> sha256 of the live file equals the event's), or
- a newer event for the path replaces the row, or
- a directory or ancestor entry replaces the path (existing branches), or
- a full verification (listing) runs: it keeps exactly the rows that are still unresolved against the tree it just captured (previously the listing carried the rows blindly and reported `pending:0`), so a full verification never loses a row for a file that has not arrived.

Cost is one stat per pending path per advance (a hash only when the file exists but differs from the event; a legitimately diverging local edit is superseded by its own local event). Files: `📸️snapshot/⏩️advance/🟦️.ts` (`pendingSettledV1`, `snapshotAdvanceV1`), `📸️snapshot/🔣️.json`, `📸️snapshot/🧬️schema/🔣️.json`, `📸️snapshot/🧪️tests/🤝️shared-generation/🔣️.json` (fixture row without `deadlineMs`). Tests (`⏩️advance/🧪️tests/🟦️.ts`): the pending test now advances the clock 30 days (so a full verification runs in between) and the row is still pending, then a newer `delete` event resolves it; the 47-minute directory test is kept.

## 2. Why content landed 47 minutes after its event on g1-server

Cause: the replica daemon on g1-server was not applying peer events for hours and then caught up in one batch after it was restarted.

Evidence:
- `.cache/f/daemon.lock`: current daemon pid 59150, `startMs` 17:27:10; `state.ckp` last written 17:27:05; `machine.json` rewritten 17:27:28 (restart). `ps`: started 5:27 PM.
- I joined every peer `put` event of the last 12 h to the live file (size equal to the event's bytes) and looked at when the file landed. 135 files of g1-m15 whose events span 11:56:33 to 17:27:23 all have mtimes between 17:27:39 and 17:28:34; the same burst holds files of g1-m01, m02, m03, m05 (1740 files, events from 14:44:49), m07, m08, m11, m12, m14, m16, m19. So the daemon applied nothing from any peer from at most 14:35 until its restart at 17:27:10, about 2 h 50 min, and for m15 the oldest applied event was already 5.5 h old.
- Current daemon is healthy: `repo ./📜️script.ts status` (replica dir) shows apply p50 1.9 s, p95 5 s, every origin 0 to 67 events behind, incoming queue 10. `fleet status`: no replica backlog entry for g1-server.
- The apply stall left no log of its own: `.cache/f/host-log` stops at 15:47, `faults/` has no replica entry, and the previous daemon's process is gone. The recorded recurring failures (`blocked` and `blocked-publish-lag` 1728 each, last 18:04; `loop-blocked-in-idle` 31, last Dec 7 15:47) are the only trace and point at an event loop that does not run its apply turn under the load of this host (load 45 to 55, 12 GB swap). I cannot prove the exact blocking call, so I do not claim a code fix: this is reported with evidence, not fixed.

Consequence and what protects consumers now: a stalled daemon produces exactly the "event before content" gap (a journal event readable by every consumer while the file is not in the tree). With step 1 the snapshot is exact in that case regardless of its length. Recommended follow-up (separate lane, replica owner): surface "applied cursor older than N min while the store head moves" as a fleet-status alert for a stalled apply loop; today `fleet status` shows only the per-origin "events behind" of the status command, which was not visible fleet-wide.

## 3. Promotion and verification

- `SEMIO_REPO_SEAL=promote SEMIO_LANGUAGE=en repo fleet status`: exit 0, `Sealed snapshot a4f0906e89e2 (promoted)`; all pointers (preflight, dependencies, runtime, current, pinned, utility, cache, ledger, task, entry) promoted, 3486 to 3753 files each.
- Rerun through `repo test-file`, default offload (no environment override) after promotion: `⏩️advance/🧪️tests/🟦️.ts` passed (46 pass, 0 fail, 22.8 s, ran here) and `🤝️shared-generation/🟦️.ts` passed (2 pass, 0 fail); `test-file: 2 passed, 0 failed, 112.8 s`. The remote bounce loop no longer appeared as a blocker (the latency-s cap is promoted with the same snapshot).
- Ticket not closed. Scratch under `🗑️generated/snap-x/` was deleted.

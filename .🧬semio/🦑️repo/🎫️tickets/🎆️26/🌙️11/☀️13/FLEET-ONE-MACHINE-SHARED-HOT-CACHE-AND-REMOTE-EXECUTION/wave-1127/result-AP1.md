# AP1: why B152428 and B154327 failed at apply

## Findings (measured, not inferred)

1. Both batches failed in the apply read-back, not before it. The live files are byte-identical to the stage content (sha256 equals the `after` of the entry) and carry a new inode born at the batch end second (sealed/.ts born 18:23:50, graph/load/.ts 18:38:52). No later write touched them.
2. The FAILING row was left landed, never rolled back, never recorded. Hash census of every entry against live:
   - B152428: RC1a 11/11 entries live = after (landed). RC1b, RC1j, RC1k, RC1h, TG4: all live = base. 0 rolled back.
   - B154327: N7g 9/9 entries live = after (landed). CM4b 5/5 live = base (the "1 landed changeset rolled back"). EN1c, AW1a (5 peer-edited files), CH1a, CM4a untouched.
   - Cause in code: `landBatchV1` pushed a row into `applied` only AFTER its read-back passed, and the rollback loop walks `applied`. The row whose read-back threw was therefore skipped by the rollback. Counts 0 and 1 are the rows applied BEFORE the failing one. Nothing landed in `landings.md` for RC1a/N7g (no landings entry), so they are live but unrecorded.
3. Why the read-back failed within ms of the rename is not provable from artifacts (the file holds the right bytes now). Defects that make any transient fatal:
   - `liveHash` has `catch{return null}`: any read error (EMFILE/EBUSY/ENFILE under a 20-job fleet at "memory pressure raised") equals "content differs".
   - One sample, no retry, same text for "unreadable", "another writer", and "base moved before apply".
   - A concurrent edit of someone else in OTHER hunks of the same file (replica install by atomic rename, or a peer on this machine) failed the whole 3 h gated batch although the landed hunks were intact.
4. Cross-batch interference is ruled out: apply phases were 15 min apart (18:23:50 vs 18:38:52), different areas (remote-cache/caching-cargo/land vs graph/process/resident), disjoint paths, each under its area locks. B152428 does not appear in B154327's rollback and vice versa (rollback ids belong to CM4b only). The overlap 15:43-18:23 was gating only. slots.sh cap can go back to 2 as far as apply is concerned.
5. Replica (coordinator's pause-file question): the replica installs by temp + atomic rename (aside-rename only on Windows EPERM), and a local newer mtime is kept (`keepNewer`, "newer-than-remote") or three-way merged (`mergeLocal`). I found no resurrect path for a deleted file in `🛬️materialise` that bypasses the HLC; a deleted `pause` with old text and mtime 15:43 matches LK1 replacing land-batch2.sh/land1b.sh at 15:41 (they `touch`/recreate the pause file) more than the replica. Not proven; ask LK1. The `🪟️write-window` directory is empty (AW1a is staging it).

## Fix (stage AP1a, /Users/ueli/semio-wave-sp/1206/AP1/a, 7 files)

- schema + policy: `verify {attempts 5, backoffMilliseconds 40}`.
- `landVerifyAppliedV1`: reads back with retries; unreadable is a separate kind (new text `apply.verify-unreadable`, en/de); bytes that differ are accepted when the three-way merge (before from the rollback point, landed after, live) is conflict free and equals live, i.e. a disjoint edit of someone else on top of the landing; otherwise `diverged` (existing text).
- batch: the row is pushed into `applied` BEFORE its read-back, so a failure rolls it back too (a diverged row refuses with `rollback.diverged` and is reported as stuck instead of being silently left).
- flow (single land): same read-back, and a failed read-back rolls back (it left the files landed before).
- tests (red before): transient EMFILE lands; permanent EMFILE rolls the row back; disjoint peer edit tolerated; clobbering edit refused with 0 rolled back reported.

## State to act on now

RC1a (B152428) and N7g (B154327) are LIVE although the batch reported them refused. RC1b depends on RC1a; re-landing RC1a will refuse as stale (live = after). Treat both as landed (record manually or let the stage check `base == after`).

## Evidence and caveats (update)

- Tests: new file `🚉️land/🧪️tests/🔁️read-back/🟦️.ts` (the big land test file dies at the 3 GB test ceiling; unchanged). `repo stage test`: 2 tests, 15 expects, 0 fail. The disjoint-edit test also passed alone (7 expects).
- Red-first run NOT executed against the old code (the overlay holds the fix); on the old code the disjoint-edit test fails by construction (verify-failed) and the batch rows stay `checked`.
- A bug found on the way: a failed read-back inside a rollback run recursed into another rollback (3 GB, killed at the ceiling). Fixed: only `land` rolls back.
- Batch result: rolled-back rows report `rolled-back`; a row whose rollback refuses reports `landed` with the reason (it is live).
- Direct `bun test` of land tests hangs on the bunfig preloads (any land test, also drift); use `repo stage test`.
- Precheck: `AP1a OK`, queued at the head of queue.txt.
- B184211 contains RC1a (already live): unconfirmed whether its apply passes; watch land-B184211.txt.
- cap=2 is safe for apply (no cross-batch interference found).

## Follow-up: the "3 GB blocker" and the red-first run

- The unchanged `🚉️land/🧪️tests/🟦️.ts` passes on AP1a's code: 78 pass, 0 fail, 348 s (stage run 436 s), no ceiling stop. The earlier 3 GB death was the file run WITH my "stays unreadable" test and the rollback recursion (flow rolled back inside a rollback), not an original leak. No AP1b was needed; no peak figure was measured, so no memory-budget law was added. The original file on the unpatched live code was not run by me (peers ran it green earlier).
- Red-first (stage /Users/ueli/semio-wave-sp/1206/AP1/r holds only the new test file, so the overlay runs the LIVE apply code): 0 pass, 2 fail.
  - transient/permanent unreadable test: expected `failed`, received `landed` (live code ignores the read port and keeps the failing row landed).
  - disjoint-edit test: "An apply of the batch failed (lib/a.ts no longer has the landed content); 0 landed changeset(s) were rolled back", the exact B152428 message.
- With AP1a: 2 pass, 0 fail.

## Watch of B191051 / B191217 (20:46)

1. CW1/a3 edited at 20:09 while B191217 (start 19:12:17) carries it. `landBatchV1` calls `landChangesetV1(directory)` once per stage at the START: it reads every tree file into `changeset.bytes` (memory) and hashes `after`. Gates judge the union of those in-memory bytes (`landChainUnionV1`) and `landApplyV1` writes the same bytes; the stage directory is never read again (only the live tree is compared with the bases). So the apply lands exactly what the gates judged (the 19:12 content), NOT the 20:09 edit; no untested content can land. Consequence for CW1: after B191217 lands (or even partly), a3's edited tree has bases that no longer match live and must be restaged; its 20:09 edit is not in the batch. (a3's tree files newer than 19:12:17: cargo/🟦️.ts, custody/🟦️.ts and tests.)
2. Per-row check after apply: `python3 T/🧰️scripts/H403/verify-rows.py T/🗑️generated/H403/land-<id>.json` prints, per row, reported status vs live (live=after / live=base / other) and the TRUE outcome. Neither batch has reached apply yet (B191051 in gate run 2 of 12, B191217 in run 1 suite-law); no train.log correction needed so far. Note that with AP1a not yet landed these batches still run the OLD apply code (failing row stays live, so use the script on every failed batch).
3. B191217 looks DOOMED for the Rust-touching stages: run 1 (d+a+CW1a2+RX3a+RX3c) failed limits (47 s), typecheck (355 s) and rust (3749 s): group 1 exit 1 after 1726 s, group 2 "Internal error: Cargo workspace path escapes repository: ../../warm-1/🧰️framework/Cargo.toml". The overlay of the batch is `~/.l-H403/o/3f08/warm-1`, a sibling of the live repo path, so the cargo workspace resolver sees `../../warm-1/...` as outside the repository for EVERY gate run that touches a crate; bisecting cannot fix it, it only spends up to 11 more gate runs (about 1 h each) and ends with those stages refused (`cargo failed before a crate could be judged`). Limits and typecheck also failed in run 1 for real reasons. Recommendation: cancel B191217 and requeue after GP1's fix. B191051: run 1 typecheck failed, run 2 typecheck passed, no Rust touched, healthy.

## B191051 (21:16) per-row truth and batch-end fix

- land-B191051.json: RC1h LANDED (14/14 entries live = after), CM4r/RC1b/RC1j/TG4 NOT landed (live = base), RC1k red (held). Failure text: "An apply of the batch failed (...remote-cache/💾️store/🟦️.ts no longer has the landed content); 0 landed changeset(s) were rolled back" = the first accepted row (RC1h) failed its read-back and stayed live, same class as RC1a/N7g (3 of 3 batches: the failing row is always the FIRST accepted row of the apply).
- Why nothing was requeued: batch-end.py only requeued `left` reasons (overlap, limit, ...) or `queued`/crash/infra; a row of a failed batch with status `checked` and no `left` entry fell through to the final refusal line.
- Fix in `🧰️scripts/H403/batch-end.py` (atomic replace, compiled): for `batch.status=failed` and row `checked` not in `left`, read live: all entries = after -> `DONE rc=0 Landed ...`; all = base -> `REQUEUE <id> apply n/3 ...`; mixed -> unchanged refusal. Tested on a copy against land-B191051.json: 2 done (RC1k refused, RC1h rc=0), 4 requeued.
- Real actions: DONE rc=0 for RC1h and REQUEUE notes appended to train.log; RC1b, RC1j, TG4 put at the queue head (CM4r is in flight in B211655, duplicate removed).

## Why is the failing row always the first accepted row? (22:00)

Facts: in B152428, B154327 and B191051 the failing path is entry 0 of the failing row, and that path is in no other row. In B191051 the 14 RC1h files were renamed in dependency order within 6 ms (21:16:06.2927 to .2983); entry 0 (store/.ts) was the 11th, the read-back starts with entry 0 (first read after the last rename).
Ruled out with evidence:
- bytes/after mismatch or rebase mismatch: `landRebaseV1` updates bytes and `after` together; apply + read-back of the RC1h and RC1a stage changesets in a clean temp root = 0 bad (script ap1triv/repro.ts); live files hash to `after` now and carry the apply-time inode and mtime, no later rewrite.
- line endings / NFC-NFD: same path string is written and read; hashes equal now.
- replica daemon: `~/Library/Logs/semio-fleet-replica.log` has no event for these three files and none at the three failure seconds (inbound versions are logged as overwritten/kept; the only entry for them is from 03:53). Absence is suggestive, not proof, because local writes are not logged.
- fd exhaustion: kern.num_files 35158 of 245760, no kernel message ("table is full"/"too many open") in the three windows.
Not found: the transient itself (no fs_usage capture; the next apply is the chance). Everything points to a short disturbance right after the first batch apply of source files of the repo CLI itself (all three first-row files are remote-cache / graph-load modules of the running `repo`), hit by the FIRST read; I could not show who.
AP1c (stage /Users/ueli/semio-wave-sp/1206/AP1/c, chained `after AP1a`): the read-back refusal now names what it saw (hash prefix, size, inode, mtime, clock of the read: "read back: ..."), so the next occurrence is evidence. Proven on a merged AP1a+AP1c scratch stage: 2 pass 0 fail (643 s). Precheck: conflicts with the live tree until AP1a lands (`conflict:land`, `live-gone:read-back`), as expected. NOT queued: queue `AP1c /Users/ueli/semio-wave-sp/1206/AP1/c AP1a` once AP1a shows DONE rc=0 in train.log. Red-first not executed (the assertion needs the new text).

## Fourth occurrence (B204835, 22:43:01) and the daemon hypothesis

- Facts: TP1a (2 entries) landed 2/2 live, failing path = TP1a entry **1** (`observation/changes/🧬️schema/🔣️.json`), entry 0 passed its read-back. So "always entry 0" was wrong: a single file is disturbed AFTER the apply, and the read-back only fails when it reads that file after the disturbance. It is a .json this time, not only repo-tool .ts modules. BP1a and AP1a were correctly requeued by batch-end.
- Daemons around the failures (alive processes only): replica supervisor child (`shared-worktree/replica/supervisor --boot-child run`, pid 60879) started 22:43:24, 23 s after the apply; `semio-repo-watch serve` (pid 65375) restarted 22:45:04; Spotlight `mdworker_shared` workers spawned 22:42:35-22:43:37. Nothing started inside the apply second. For 18:23, 18:38 and 21:16 no surviving daemon start falls into the windows (processes that restarted and exited are not visible).
- Code read: the supervisor reloads the replica on a worktree code change ("restarting" event, runs the sealed snapshot meanwhile) and writes only its boot/restart state and sealed code directories, not tracked files; the replica install is temp+rename and logs inbound overwrites (none at the failure seconds); mdworker only reads. I found no daemon that rewrites tracked files within milliseconds, and no daemon restart that is faster than seconds.
- Verdict: the hypothesis (a watcher or self-restart rewrites the file) is possible only through a path I cannot see (a write of the same bytes or an atomic replace by a process that does not log). Not confirmed, not disproved. Capturing it needs root tools (fs_usage / eslogger) during an apply; I did not run them (no sudo). AP1c adds the observation (hash/size/inode/mtime/clock of the failing read) to the refusal, which tells us whether the file held other bytes (a rewrite) or the same bytes (a read artefact), and the inode changes show a replacement. AP1a's retries and the 3-way tolerance already make the batch survive either.

## AP1d: the TP1a failure is a different class (idempotent apply) - 2026-12-07

- TP1a's two entries (one new file, one schema.json) both have mtime/birth 22:04:32, 39 min before the 22:43 apply, and already hold the landed bytes: someone put the same bytes into live while the gates ran. The apply never wrote them; the PRE-apply check (`landBaseProblemsV1(live vs base)`) refused it with the same text "no longer has the landed content". So this occurrence is class B (live already == landed), unlike B152428/B154327/B191051 where the files carry apply-time mtimes/inodes (class A: read-back after a real apply, cause still unknown; AP1a/AP1c).
- Fix (stage /Users/ueli/semio-wave-sp/1206/AP1/d, `after [AP1a, AP1c]`): `landBaseProblemsV1(..., tolerateLanded)`; the batch (ready filter and pre-apply check) and the single-land late check pass `true`, so an entry whose live bytes equal `after` is not a problem and the apply is idempotent (rewrites the same bytes).
- Test: new case in `🧪️tests/🔁️read-back/🟦️.ts` (typecheck stub writes the landed bytes into live during the gates). Red on AP1a+AP1c: 2 pass 1 fail ("No changeset of the batch can land together", batch refused). Green on AP1a+AP1c+AP1d: 3 pass 0 fail (646 s).
- Queue: `AP1d ... AP1c` right after AP1c (AP1c is queued behind AP1a; AP1a is in flight in B002311 since 00:23). Not prechecked: it chains on two unlanded stages, so the precheck would report conflicts until they land.

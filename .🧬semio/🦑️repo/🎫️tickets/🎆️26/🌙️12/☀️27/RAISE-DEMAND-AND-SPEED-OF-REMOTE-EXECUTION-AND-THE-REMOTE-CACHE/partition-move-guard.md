# 🛡️ One check before anything of a partition is moved (planned, 27 December)

Decided by the main session: the clean-up and the two functions that move folders aside use the same check. When in doubt nothing is moved.

| Part | Who | State |
|---|---|---|
| The check: open files, working directories, leases, a build with neither, a held lock without an open file; answers `free`, `in-use`, `unknown` | lean-builds, in `🏃️process/🔒️leases/🔎️holders`, a stage of its own | agreed; starts after b7's Rust check |
| Callers: `imagelessMountSettledV1`, `quarantineNativeFixedStrayRootV1`, the reclaim step that skips a partition without a receipt | remote-cache-exec | after the check exists and `foreign-root-stage` is live |

Why: three of four older losses of a Rust partition (g1-m03-370, g1-m07-647, g1-m20-541) were moves of a partition that builds were working in. The fix that is live since 10:58 covers only partitions that have an anchor or an image.

## Agreed details

- Every error and the end of the time limit give `unknown`, never `free`.
- A working directory in the folder is a reason to keep; the line names the process.
- Between answer and rename a build can start: ask, rename, ask again for the set-aside folder, move back if somebody is there and the old name is still unused; if it was created again, leave both and name both. No lock: the builds that were hit took none.
- Windows: possibly the refused rename is itself the check. Only after a test on a real Windows machine; until then `unknown`, and a leftover has to be cleared by hand.

Below 4 GiB free (main session, built by lean-builds): only builds that the fleet itself sent to the machine may be ended, named in one line and marked to be repeated elsewhere.

## Signature (lean-builds, 15:10; not finished, not tested)

`partitionUseV1({paths, self?, timeoutMs?, writesSinceMs?})` in `partition-use-stage`, `🏃️process/🔒️leases/🔎️holders/🟨️.mjs`.

- Answers `free`, `in-use` with `holders` (`open-file`, `working-directory`, `lock`, `lease`, `recent-write` with `path` and `ageMs`), or `unknown` with a reason.
- A file written below the folder within the last 10 minutes counts as in use, measured by the newest file. For the question after the rename the caller passes the time **just before** the rename.
- Open files of other users of the machine are not visible.

## State 15:30: `partition-move-guard-stage` (22 files, after partition-use and foreign-root)

Places that move a partition or its content aside, all asking the shared check now:

1. `quarantineNativeFixedStrayRootV1`: the entries of `m`. This is the one that moved the cache index on 27 December.
2. `imagelessMountSettledV1`: the whole `m`.
3. `retainFixedUnpublishedBirthV1`: the whole partition, two renames. Found while writing the stage; not part of the incident.

- A build that waits for the caller's own lease is no holder; every other lease below the partition is.
- The quiet time of 10 minutes does not apply when `m` and `v` are empty and only declared members lie in the partition.
- The reclaim skips a partition with a backing and no receipt before it opens the store.
- Tested in a scratch copy only. Open: typecheck, a run in the real tree, the movers with real `lsof`, Linux, Windows.

## Deleting without asking (read, confirmed in the code)

`retireNativeTornReceiverV1` (`🧹️cleanup/🎛️command/🩹️torn/🟦️.ts`) renames a partition and deletes it recursively when receipt and `fixed.dmg` do not form a pair, the exclusive lease is held and nothing is attached or mounted. A receipt that does not fit the current schema counts as broken. Open files and recent writes are not asked. `partition-delete-guard-stage` is being written; it also covers two further movers in `🐚️shell/🟦️.ts`.

## What would move `.cache/b/r/m` on the hub (read, 16:20)

`readAuthoredNxCacheDirectoryV1` (`🔒️enforcement/🔌️nx/🟦️.ts:82`) asks `machinePathV1` for `.cache/b/r/m/nx/artifacts`. While the partition has no image and no anchor, that call renames `m`, with running builds in it. So nothing that starts Nx may run on the hub before the guard is live. Test overlays are safe: their `r/m` is a link, and the function leaves links alone.

## The reclaim after its two stages landed

The server of the cache role hands over to a successor with the new code by itself, after a short quiet period (corrected 17:20; the 6 and 24 hours in the log are about the process around it). The reclaim of 16:18:04 still ran the old rule, with 34.5 GiB free, and was aborted by the handover of 16:19:44. Since then no pass has started a reclaim, with 32 to 38 GiB free: the new rule is in force. `watch-reclaim.py` waits for the first start that writes `reclaim.stamp`; its record is `reclaim-watch.txt`.

## First real run of the three guards (16:25 to 16:31, `rce-guards-check-stage`)

- 13 of 14 test files green, 95 tests, among them the torn receiver with real disk images. The live cache is unchanged from 16:22:13 to 16:31:52.
- Red: `🔎️holders/🧪️tests/🗂️partition.test.ts` does not load, its import goes eight levels up instead of five (reported to lean-builds).
- The fast type check reported 73 errors: 33 because new files were not listed in `bases`, two of our own in tests, the rest older ones in changed files and in importers. Repairs are under way; a second run follows.

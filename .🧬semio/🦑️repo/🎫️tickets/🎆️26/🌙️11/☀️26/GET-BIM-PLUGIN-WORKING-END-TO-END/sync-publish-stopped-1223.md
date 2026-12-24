# g1-m15 publishes nothing since 2026-12-22 19:12:49

Read only, checked 2026-12-23 08:56 to 09:10. Nothing was changed, restarted or confirmed; no build or test ran.

## 1. Cause

The daemon has locked its own publishing. Its attestation (`/Volumes/semio-store/v1/origins/g1-m15/attest.json`, 09:05) says `manifestBasis: "none"` and `publishGround: "basis"`. With any ground other than `ok`, `publish_pass` returns at once and publishes nothing. The daemon goes on receiving. 55 full scans since the restart all ended with "0 published".

How it got there:

| Time (22 Dec) | Event |
|---|---|
| 19:01:11 | Daemon starts, publishes again from 19:07:40 |
| 19:12:49 | Last journal entry of g1-m15 |
| 20:10:52 | Loop stops making progress in the publish step (the log at 20:30:52 says 1200 s without progress) |
| 20:11:04 | Newest event in the snapshot that g1-m05 stores at 20:17 |
| 20:30:54 | Daemon restarts itself with a state saved before 20:10:52 |
| since then | basis `none`, 0 published |

At a start the daemon proves its saved state against the newest snapshot. If the snapshot is newer than the state, the proof is dropped (`⚙️engine/🧾️proof/🦀️.rs:123-124`, variable `beyond`): no message, no finding, no second attempt until the next start.

- Observed: the lock, the times, and that no `manifest-unprovable` finding is open. The two other ways to basis `none` would have noted one.
- Inferred: that it was the `beyond` branch. The code read is from 22 Dec; the running binary is from 20 Dec.

What it is not:
- **Not the held stale put of g1-m01.** That holds incoming puts of another machine. `repo replica confirm` would not unlock publishing.
- **Not the slow sync itself.** That probably caused the stall and so the restart, but the lock is a separate defect.

g1-m10 also attests basis `none`; g1-m03 and g1-m04 attest `save`. All three are locked with `publishGround: basis` too. Their cause was not examined.

## 2. Does the prepared fix solve this?

No. `sync-backlog-1222b.patch` does not touch this code. It may make such stalls rarer, but it does not lift the lock. Missing is a small extra fix: on `beyond`, repeat the proof once the daemon has caught up with the snapshot, and note a finding while publishing is locked.

The patch itself is still **NO-GO**:
- It no longer applies. `git apply --check` fails in `⚙️engine/🦀️.rs` and `🔄️engine-refresh/📮️publish/🦀️.rs`, which others changed since yesterday. It needs a rebase.
- `replica-engine` with the 12 engine tests and the full suites never compiled or ran.
- The 2 failures are in `replica-apply` (membership fixture). They do not come from the patch: that folder is unchanged and its Python oracle fails on live too.
- The last three corrections have had no second review.

## 3. Are the local changes at risk?

**They exist only here.** Of 499 paths logged as unpublished since 19:12, 474 differ from the fleet: 275 have no journal entry at all, 163 are edits with no newer foreign version, 36 have a newer foreign version. 13 already equal the head, 12 are gone (temporary patches and notes in two ticket folders). The log is capped, so there can be more.

**Incoming versions do not simply replace an unpublished edit.** The daemon merges line by line, or keeps the local file if the two clash. Before a merge it puts the local version under `.cache/f/lost`. Since 19:12 it kept 147 copies; all 147 match their recorded digest. 34 of them hold local bytes the store does not have: 23 `Cargo.lock`, 3 `📋️build-owners.json`, 8 source files.

BIM and shell related source files among the 34 (folder under `.cache/f/lost`):

| Time | Folder | File | Own lines now |
|---|---|---|---|
| 05:59 | `1798034313872-172c0278b68b` | bim `✏️editor/🖥️play-app/🦀️.rs` | all present |
| 06:17 | `1798035333569-40d74cd7c005` | `🏛️ShellHost/🍞️transient-notice/🟦️.tsx` | all present |
| 07:29 | `1798039716545-d23832c0a7fc` | `🏛️ShellHost/🧵️backbone-worker/📬️document-event-messages/🟦️.ts` | all present |
| 08:21 | `1798042898620-3b4c83e632db` | same file | all present |
| 07:30 | `1798039697238-80de5151ab3d` | `🖱️ui/🌐️i18n/⚙️configuration/🟦️.ts` | all present |
| 08:27 | `1798043220991-a6597c61113f` | `⚛️react/🧪️tests/🎚️config/🟦️.ts` | all present |
| 06:17 | `1798035361645-205999e03f6f` | `🧵️shard-worker-source/📨️message-handler/🟦️.ts` | **3 missing** |
| 06:17 | `1798035265275-fadacbff26f0` | `📮️shard-client/📨️messages/🟦️.ts` | **1 missing** |

Also there: the bim `🏢️model/Cargo.lock` (07:53 and 08:01).

"Own lines" are the lines our version added to the base the other machine wrote on. In the last two files our `actor-dead` message is gone and `trap` stands there instead. Both were saved again at 06:29, 12 minutes after the merge, so it may have been a deliberate edit. **Please check.**

Kept published (not local-only) shell files: `ShellHost/📬️artifact-opening/🟠️open-entries` and `📤️document-transfer-tabs/🔶️scope` (06:17), `🚀️plugin-lifecycle/🧱️lifecycle-state-and-install` (07:30), and four under `🌉️mcp` (20:17 to 20:22).

Remaining risks:
- **Lines of others missing here.** 12 files lack lines of the newer fleet version. Some may be deliberate edits or not applied yet. The known defect g1-server-1301 (merge against the wrong base) can also cause it. Publishing them could undo other people's work:
  - `🏛️ShellHost`: `📤️document-transfer-tabs/🔶️scope` (25 lines), `📬️artifact-opening/🟠️open-entries` (4), `🚀️plugin-lifecycle/🧱️lifecycle-state-and-install` (2), `🔶️core` (1), `🟦️.tsx` (1), `🧵️backbone-worker/📬️document-event-messages` (1)
  - `🔌️PluginRuntime`: `🛰️runtime-singletons` (9), `🟦️.tsx` (2), `📬️typed-result/fault-notices.test.ts` (1)
  - `🧵️shard-worker-source/🔌️actor-loading-and-replies` (19)
  - `🌳️Tree`: `🔎️search/🎛️box` (4), `✏️rename` (3)
- **A short window after unlocking.** The drift audit resets files that differ from the fleet and are not known as pending. While locked it leaves them alone. Between unlocking and the first full scan it could reset single unpublished files, with a copy under `lost/`. It looks at few files per turn, so this is unlikely but possible.
- An edit made exactly while an incoming version is installed may be overwritten without a copy (older suspicion, not proven).

So keep the backup outside the tree, and refresh it right before a restart.

## 4. What the user would have to do

End the sync service once; it restarts by itself within seconds and repeats the proof. The README of the shared worktree names this way (`kill <pid in .cache/f/daemon.lock>`):

```bash
kill 34578
```

Check the pid in `.cache/f/daemon.lock` first; it changes with every restart.

- **Why it should work:** the newest snapshot is from 03:33 today, older than the state saved at 08:55. New snapshots usually appear from about 18:30, so do it before then. Not guaranteed: the proof can also fail for another reason.
- **Risk:** the night's work, at least 474 files, then goes to about 20 machines, unfinished states included, along with the possible undoing of others' lines listed above.

Before: refresh the backup, check the 12 files and the 2 shard files, pause writing.
After: `attest.json` should show `manifestBasis: journal` and `publishGround: ok`, and the log should show "Published …" (yesterday 6.5 minutes after the start). Then compare the tree with the backup.

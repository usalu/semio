# 🌿️ The `git` step of the hub daemon (29 December, 01:35)

Read only. No machine calls. Hub binary `b39454b6` (pid 38950, checked by hash). Its source commit is not recorded (file of 20 December, 14:21, between `cb12bded8d0` and `d9a463a0f42`): the source read is `d9a463a0f42`.

## Answer in short

The step is slow because it never finishes its job. The hub's stage has stood at `waiting` / `objects-missing` since **21 December 18:42 UTC** (`.cache/f/git-index.json`), and every run does the same work again. Nothing outside triggers it.

## 1. What runs, and what takes long

`Glue::publish` → `Glue::apply` → `Glue::watch`, all on the loop thread. On the hub (archivist) `publish_stage` calls `Stage::publish` with the object preparation:

| Order | Step | Kind | Time measured |
|---|---|---|---|
| 1 | `index_signature` (stat) | free | - |
| 2 | `git write-tree` of the real index | writes objects and the index | in the loop: under 0.4 s (sampled); not run by me |
| 3 | `known_of` (kept in memory after the first time) | temporary index | - |
| 4 | `git diff-tree -r` known tree → local tree | read | in the loop 8.2 s and 15.4 s; singly 14.3 s (1.4 s CPU, the rest waiting) |
| 5 | `unsafe_links`, `prepare_stage_inputs` (publishes loose object files and changed paths, in the daemon) | writes | about 11 s of the run were no git child (inferred: this step) |
| 6 | not prepared → health `objects-missing`, signature **not** certified, retry at most 30 s later | - | - |

The two trees differ in **51,047 paths** (30,626 added, 17,984 changed, 2,437 removed; 46,964 new objects).

Other commands, measured singly on the hub (load average 50 to 87, niced, `GIT_OPTIONAL_LOCKS=0`, `core.fsmonitor=false` as the daemon pins it); index 52.9 MB, version 4, **411,123** entries, 14 packs:

| Command | Real | Used by |
|---|---|---|
| `rev-parse HEAD` | 0.04 s | `git_broken` |
| `ls-files -u` | 1.25 s | `unmerged` in apply |
| `ls-files -s -z` | 2.36 s | `stage_missing` |
| `cat-file --batch-check`, 46,964 ids | 2.2 s | `missing_objects` |
| `diff-tree -r` | 14.3 s | publish |
| `diff-files` (stats every entry, as `update-index --refresh` does) | 24.3 s (14 s system) | only `adopt_stage` |

Not measured, because they write: `write-tree`, `read-tree`, `update-index`.

### Why it can never finish (source, plus a sample)
`Hosted::prepare_stage_inputs` publishes only objects that are **loose files** and then asks that every unknown object is published. Of 2,000 sampled new objects 67 (3 %) are loose files; the first id the health record waits for exists only in a pack. A packed object is never prepared, so the answer stays no. Not checked: how many of the packed ones the register already holds from earlier.

## 2. Why so often

- **The cadence, not a trigger.** `git_gap` waits 9 times the cost of the last run, at most `gitMaximumGapMilliseconds` = 120 s. 107 runs over 5 s between 20:00 and 00:27 UTC, median 26.9 s (12.6 to 58.3 s); 94 of 106 pauses were 90 to 120 s. So every run at the cap was slow: about one fifth of the loop's time.
- **Who rewrites `.git/index`:** in two sampled windows (01:27 to 01:33 local) the writes fell together with the daemon's own `write-tree`. No other `git` writer was seen (only children of the daemon were listed, and the index time was watched). It does not matter here: the signature is never certified, so the run repeats with or without a rewrite.

## 3. Own thread (for the program after the present candidate)

**First the cheaper repair**, which removes almost all of the cost:
1. Do not repeat a failed preparation while index signature, base register and known tree are unchanged and no new object has arrived (members already have this: `apply_retry` / `apply_waiting`). About 20 lines.
2. Let the preparation succeed for packed objects (publish them from the pack, or accept what the fleet's packs hold). A design decision, not a line count.

**Then the thread.** The reading part (steps 1 to 4 and `unsafe_links`) can run on a worker like `reap_daemons` does, with the result taken into the loop. Inputs are copied before it starts: base register, index-realm registers, `applying` marker, rebase request. While it runs:
- only one git job at a time: `apply` and the healing in `watch` do not run (`write-tree` and `adopt_stage` both take `index.lock`);
- the result is dropped when the index signature, the base register (hlc) or any index-realm register changed (the `current()` check exists for the signature);
- `prepare_stage_inputs`, `emit`, `set_health` stay on the loop, since they change the replica.

Follow, publish and receive of ordinary files may go on. Size, estimated: `Stage::publish` split into plan and commit, `Host` inputs made owned, a job channel in the glue: 200 to 300 lines of Rust plus tests. `apply` and `adopt_stage` (24 s of stats) would need the same later.

## 4. The watchdog at 22:58 (21:58:06 UTC)

**Nothing shows that the git step caused it.**
- The boot stage ends the daemon when the heartbeat of its watchdog is older than 30 s (`the watchdog of the daemon fell silent`, `🥾️entry/🟨️.mjs:909`). A long loop turn has its own limit of 20 minutes. That the heartbeat runs on its own thread is my inference.
- The last git run had ended at 21:55:28; the next was due about 21:57:28. The last logged turn ended at 21:57:25 (10.8 s, `fleet` and `publish`). So a git run **may** have been running unlogged when it was ended; there is no record either way.
- The first turn after the restart was 111 s long, 54.7 s of it git.

## Not done
`apply` and `watch` were not timed apart from `publish` (no child of theirs showed in the two samples). How much of a run is the preparation in the daemon is inferred. My own measurements added to the load of the hub for a few minutes.

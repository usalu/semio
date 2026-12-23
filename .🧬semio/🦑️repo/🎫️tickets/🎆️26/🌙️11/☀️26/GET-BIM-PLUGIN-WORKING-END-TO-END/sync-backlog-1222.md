# Sync fix: status (2026-12-22, afternoon)

**Rollout: NO-GO. No Rust test has run yet**, neither on the unpatched source nor on the patch. The machine is reserved for the BIM build; the runs start when that session gives the word.

The part below the line is the morning diagnosis. It is kept for its measurements. `sync-backlog-1222.patch` no longer applies and is replaced by `sync-backlog-1222b.patch` (applies to the live tree, `git apply --check`; not applied, not compiled).

## What changed since the morning
- g1-m20 and g1-m10 changed the same files between 11:34 and 14:06. Live source now publishes at most 256 paths per step, gives applying as much time as the last step took (at most 20 s), and uploads a file only once it is to be published. My own share of time and "arrivals first" are therefore dropped.
- The running daemon is older than all of this.
- Slow turns began at about 14:00 UTC (06:00 here). Before that a turn took 1.5 s, afterwards 40 to 280 s on average per hour, almost all of it in publish.
- `g1-server` is merging these changes and asked for no parallel edits (`g1-server-1296`, `g1-server-1301`).
- Live source fails 8 of 248 engine scenarios according to g1-m20 (`g1-m20-475`). Not reproduced here yet.

## What the patch does
| Part | Change |
|---|---|
| Journal index | One index of all journals, kept in memory; a refresh reads only changed segments. It answers every question that so far read all journals again in each publish round. About 130 MB (estimate from 715,115 lines and 338,630 paths). |
| Apply order | `.gitignore`, then per class new files, then the oldest change first. Rust now matches the "new files first" rule that the TypeScript twin already had. |
| Retries | A path that could not be applied is tried again after 30 s, at most 8 per ranking; large copies continue one after the other; lower classes get a place when new files keep flooding in. |
| Memory | The attestation digest keeps 64-bit hashes instead of a third copy of all paths (about 490 MB, estimate). |

## The two extra findings
**Memory.** Measured on g1-m15: 2,887 MB now, peak 4,842 MB, nearly all malloc. The register holds 1,296,211 files. From the code: no single leak, but several full copies of all paths that are built only after start (digest, case index, module index), journal reads of about 280 MB per publish call, and saves that copy the whole state (about 1 GB for a moment). The patch removes the digest copy and the journal reads. Left for later: the save copies, the case index, and maps that are never pruned (`echoes`, `lineage`, own change sets). The split between these is an estimate, not measured.

**Order.** Newest first puts a use before its definition whenever a queue exists; the longer the queue, the longer the gap. Limits of the new order:
- It knows only the newest version of a file. A definition that was edited again later can still arrive after its use, unless the file is new.
- When new files have kept arriving for 10 minutes without a pause, an older edit or delete may go before them. It is taken only if it is older than all of them, so the one exception is a new file that was edited again since.
- A fresh small edit now waits behind older ones. With a long queue that is a real cost; it is the price for builds that fit together.
- Change sets older than 900 s are still released and applied file by file.

## Git objects from g1-server (read-only check, 18:50)
- **Intended.** `hybrid-model.md` ("Part of `.git` is shared: `HEAD`, `packed-refs`, `objects` and `refs`") and the README (Git state) say so, and the daemon has its own step for it (the archivist publishes its stage with its loose objects). It is not a gap in the ignore rules. Index, configuration, logs and hooks stay local.
- **Amount.** Between 18:32 and 18:47 g1-server published 16,576 loose objects (39.7 MB) and in the same hour 21 worktree files. Of the 6,833 already here, 5,354 are trees and 1,479 blobs. That fits a snapshot of the archivist's stage; which action caused it was not checked.
- **Effect here.** 9,743 of them were still missing at about 18:51, out of about 11,200 queued files. Loose objects have the last apply class, so they do not go ahead of source files. They do keep the queue long: at 528 to 784 files per turn and 140 to 256 s per turn, roughly 30 to 60 minutes.
- **Not the main cause.** In those turns publishing took 103 to 209 s and applying 26 to 41 s. Publishing is what this patch changes.
- **Restart.** At 18:53:54 the watchdog of the daemon here fell silent and the daemon was ended (137) and started again. It is the only such entry in the current log. The cause is not known; my compile was running at the time and may have contributed.

## First Rust results (18:55, patched source)
- `replica-engine-history`, `replica-apply` and `replica-engine-follow` compile with the patch.
- `replica-engine-history`: 2 of 2 pass (journal index against a full read of the store after every change).
- `replica-apply`: 25 pass, 2 fail. The new test for the edited large file passes. The failures are `the_membership_fixture_reconciles_every_vector_and_replay` and `the_membership_fixture_agrees_with_the_python_oracle`, both at "workspace-shaped multiline text is untouched". Not caused by the patch: the `merge` folder is the same in live, and its Python check fails on live too. Not investigated further.
- `replica-engine-follow` has no tests of its own.
- `replica-engine` (12 new and changed scenarios) has not run and not compiled yet: the live workspace could not be loaded. `drawing/Cargo.toml` names nine crates without a manifest here, and `flow/artifact-nodes` used an undefined `gltf`. For the test only, my stage holds four manifests in versions that fit together. They are not part of the patch.

## Reviews
Four independent reviewers, six rounds. The first round found two real faults in the new order (a link deleted on all machines; new files judged by old ignore rules) and several ways to wait for ever. All are corrected. The later rounds found no new way to lose or revert work, only ways to wait too long, and one older test that expected newest first. Those are corrected too. The corrections after round four (which lower path may go early, turns among retries, large copies continue every turn) were reviewed in round five.

Round five (a third reviewer, by reading only) found one way to lose an edit. A large local file is hashed over several turns, and the saved position was tied only to path and length. An edit of the same length in the part already hashed gave a hash made of old and new bytes. The file then counted as equal to the incoming version, the edit was never published, and the next incoming version overwrote it. The gap exists in the live code too; this patch would have made it more likely, because small files no longer reset the position. Corrected: the position is also tied to write time, change time and inode, and these are checked again after the last byte. On Windows only length and write time are available. Tests: `a_file_edited_between_two_slices_is_hashed_again_from_the_start` (fixture `digest.json`, expected hashes from Python's hashlib) and `an_edit_made_while_a_large_file_is_checked_is_never_lost`.

Also corrected: a large copy whose file got a newer version no longer blocks the other large files, and a long local file that has to be checked counts as large. Not changed: an edit that is let through early can arrive before an older new file that still waits for its content. 

Round six (a fourth reviewer, by reading only) confirmed the correction and named three smaller points, now corrected: a large file that is rewritten all the time gives its place to the next large file (test `a_large_file_that_is_written_all_the_time_does_not_hold_back_another_large_file`); a small file no longer frees another file's place; the register now records the write time of exactly the bytes that were hashed. These last three are not reviewed, and nothing of the patch has been compiled yet.

Older and still open (suspected, not caused by the patch): when a local version is replaced, its copy under `lost/` is made before the new content is staged. An edit made during that staging is overwritten without a copy.

## Test route
The Cargo command in the procedure below does not work: `.cargo/config.toml` refuses compilers that `repo` did not start. The guard was not bypassed. Instead: `repo stage cargo <stage> --store=shared --configuration=prototype -- test …`, which compiles live plus the staged files in an overlay and writes neither.

| Test | Result |
|---|---|
| TypeScript `apply-class`, `created-first` | 5 of 5 pass (before the last corrections, which touch only Rust) |
| Python model `🐍️.py` | agrees, 34 of 40 scenarios (6 outside the model, as before) |
| Rust, unpatched | stopped while compiling, no result |
| Rust, patched | not started |

## Related
- `sync-backlog-rollout-1222.md`: rollout plan.
- `sync-backlog-symlink-bug-1222.md`: an older bug found on the way.

---

# Why g1-m15 barely applies incoming files (2026-12-22, read-only diagnosis)

## Result
Slow, not stuck. The apply shares one thread with the publish phase. A loop turn lasts about 2 to 3 minutes, almost all of it in the publish phase, and below 2,000 queued paths the apply gets a fixed 500 ms of each turn.

Paths below are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica`.

## Measurements
- `state.ckp` (saved after a turn that changed something) written 08:42:25, 08:44:35, 08:47:31: turns of 130 to 176 s.
- 12 samples (`sample 62294 2`) between 08:43 and 08:48: 11 in `publish_pass`, 1 in `follow_within`. CPU mostly 0 to 10 %, state `U` (waiting for I/O).
- Inside `publish_pass`: `engine_history::stored_shas` (first 5 s sample: 4,006 of 4,069 main-thread samples, in `open` and `read`) and `blob::store_blob` / `touch_blob` to the NFS store.
- `lsof`, 08:52 to 08:54: the publish phase goes file by file through `✏️s/🔌️plugins/🏙️bim` in path order.
- Queue: 1,894 at 08:43, 1,829 at 08:49, 1,828 at 08:55 (net; arrivals not separated).
- Store (NFS): 183 segments, 249 MB, 707,000 lines. Listing them 4 to 6 s, opening them 24 to 31 s, reading all 42 to 54 s (two runs, Python, daemon running).

## Root cause
1. **The whole journal is read again on every publish pass.** `🔄️engine-refresh/📮️publish/🦀️.rs:330` and `:337` call `history::stored_shas` (`📜️engine-history/🦀️.rs:80`), which `read_to_string`s every segment of every origin. The cache lives for one pass only. `Replica::event_knows` (`⚙️engine/🦀️.rs:639`), used on the apply path, rescans whenever a new event was folded, which at about 66 events per minute is practically every turn.
2. **The apply gets a time slice per turn, not a share of time.** `🏃️daemon/🦀️.rs:313` (`follow_slice_milliseconds`): 500 ms below `catchUpQueue` = 2,000, 4 s above, 20 s while draining. Refresh, ranking and the set gate come out of the same slice (`🔄️engine-refresh/🛬️follow/🦀️.rs:45-158`). 500 ms in about 150 s is 0.3 %.
3. **The verification walk has no time bound.** `🏃️daemon/🦀️.rs:524` publishes `walkChunk` = 2,000 paths in one call. The bounded `walk_turn` (`:291`, 200 ms) is used only by retired replicas (`:439`). This walk runs because trust was lost (kind `journal`, about 06:48; `sweep.state = verifying`).
4. **New arrivals wait behind the old plan.** `follow_plan` (`🔄️engine-refresh/🛬️follow/🦀️.rs:72-79,157`) is re-ranked only once it is empty, and nothing clears it when events are folded. Ranking is newest first, but `follow_cursor` also has to wrap before newer entries are picked. So the g1-m22 and g1-m18 files of 07:30 and 07:51 sit behind the whole older plan. This follows from the code; I did not trace those particular files.

Likely reason for the fast drain around 07:00 (inference): with more than 2,000 queued the replica drains, the slice is 20 s and the watch duties run rarely. Below 2,000 it falls back to 500 ms, and the queue has hovered at 1,400 to 1,900 since.

## The suspects
| Suspect | Finding |
|---|---|
| Apply waits for a full sweep after trust loss | No. `follow_slice` needs only store reachable, sync on, not retired. The walk slows it indirectly (same thread). |
| One incomplete set blocks everything | No. `🛬️engine-follow/🧳️sets/🦀️.rs` holds only that set's members. But sets not reached within half the slice are held for that turn, so a 500 ms slice moves few sets. |
| `held-stale.jsonl` (283 MB, 646,462 rows, 411,107 distinct path and hlc) read every pass | No. `⚙️engine/🧾️held/🦀️.rs` reads it incrementally; `digest::read_audit` reads it whole only in a proof pass. It grows without bound (306,000 `publish-held`, 166,000 `retired-origin`), a separate problem. |
| `.git` paths in the queue | Intended by the code: `git_shared` (`../🚧️boundary/🛂️policy/🦀️.rs`) and README "The root `.git` is shared by an allow-list" share `objects`, `refs`, `HEAD`, `packed-refs`. CLAUDE.md says "`.git` is never shared"; that sentence and the implementation disagree. Since 12-19 only g1-server writes `.git/` events; they are 294,000 of the 707,000 journal lines. |
| Native build, Claude `git` processes | Not measured. The samples show waiting on I/O, not on CPU. |

## Patch (`sync-backlog-1222.patch`, NOT applied)
15 files, including the reviewer's corrections (`sync-backlog-review-1222.md`). `git apply --check` passes on the live tree, `patch -p1` applies on a scratch mirror, the JSON parses and `rustfmt` parses the Rust files. **Not compiled, no test run.**

| Change | Where | Test |
|---|---|---|
| Journal hash index instead of a full read per publish pass | `📜️engine-history`, `⚙️engine` (`event_knows`, `stored_by_any`), `📮️publish` | `the_index_equals_a_read_of_the_whole_store_after_every_change_of_a_journal`, fixture `🧬️journal-changes.json`; the existing `hashes.json` test |
| New events go ahead of the old plan | `🛬️engine-follow` (`arrivals`, `admit`), `🔄️engine-refresh/🛬️follow` | `a_new_file_is_applied_before_the_old_backlog`, fixture `🆕️arrival-before-backlog.json` |
| Apply earns a share of slow turns | `🏃️daemon` (`follow_allowance`, `followSharePercent` = 25) | `a_waiting_queue_earns_the_follow_a_share_of_slow_turns_on_a_fake_clock`, vectors `🚰️follow-share.json` |

### Reviewer corrections, checked against the design
| Correction | Test | Check |
|---|---|---|
| Plan ranked again after 10 minutes, so skipped paths are retried | `a_rename_whose_new_half_was_skipped_arrives_when_the_plan_is_ranked_again` (`⏲️skipped-rename.json`, fake clock) | Fits: the re-rank starts without cursor, and arrivals and held members are merged after it |
| The 8 longest waiting follow the first entry after arrivals | `an_old_file_is_applied_under_a_constant_stream_of_new_events` (`🐢️old-under-stream.json`, fake clock) | Fits, but needs a turn that handles at least 2 paths |
| A segment with a non-JSON line keeps no stamp | new steps in `🧬️journal-changes.json`: half a line read again, a zero-filled hole filled at the same length | Fits the invariant; read counts fix the behaviour |

Two limits remain, both only when arrivals are at least as fast as applying:
- A turn that handles a single path applies the first entry only; with arrivals in every turn the 8 oldest never get their turn.
- `oldest` leaves out stuck paths. A skipped old path is tried again after a re-rank only when the plan reaches its place, behind the arrivals.

### Plan refresh
- "New" means an event newer than the newest queued event of the same origin, so machine clocks are never compared with each other.
- The new paths are merged into the plan in `apply_key` order. A path has one manifest entry (its newest), so order per path stays by hlc.
- The set gate is unchanged, so sets stay all-or-nothing. Members held by the gate now stay planned for the next turn; before, they dropped out until the whole plan was empty, which the merge would have turned into a long wait for a new set.
- Within a lane newest goes first. If arrivals are as fast as applying, the oldest paths wait.

### Share of time
The allowance is capped at the drain slice (20 s), so a 150 s turn gives about 12 %, not 25 %. That is still 40 times the 500 ms of today.

### Walk batches: unchanged
A loop turn already publishes one batch of 2,000 and then applies, so applying runs between two batches. Applying *inside* a batch is left out: the pass decides bursts and deletions from state collected over the whole pass, and applying changes `files`, `manifest` and `queue` under it.

### Can the hash index miss something?
Invariant: after a refresh it holds what a read of the whole store would find. The test checks this against such a read after every step.

| Case | Why it is not missed |
|---|---|
| Truncated last line completed later | the length changes, the whole segment is read again |
| Append repair cuts a segment and writes other events at the same place | changed segments are read whole, never from an offset |
| Segment replaced, same length | identity (inode) and times change |
| Rotation | a new name is read; the previous newest is opened once more |
| Late bytes in an older segment (relay catching up) | its stamp differs |
| Compaction removes a segment, or an origin folder goes | its hashes are forgotten, as a full read would not find them |
| Listing, open or decode fails | known hashes are kept and the file is read again next time |
| Clock differences between origins | no hlc and no local clock is used; file times are compared only for equality |
| Daemon restart | the index is in memory only, so everything is read |

Forgetting removed segments matters in both directions: a missing hash can let a stale copy be published, and a surplus hash can let `replaces_local` treat a local file as already published.

Assumptions, not proven by a test:
- A write changes the length, the times or the identity as the server reports them. A same-length rewrite within one timestamp tick right after a read would be missed; only the append repair rewrites in place, and it runs at a later append.
- Older segments are asked by name, so their attributes can be as old as the NFS attribute cache (this mount: `acregmax=1`, 1 s). The newest segment of each origin is opened, which revalidates it.
- On Windows the stamp is only length and modification time.
- The fixtures run on a local disk, not on NFS.

Cost on this store is an estimate from the measurements above: about 22 opens plus listing and `stat`, then only changed segments (at most 4 MB each), instead of 249 MB. The index stays in memory, on the order of 100 MB.

## Test without writing to the shared tree
A mirror of the workspace: symlinks to the live tree, with real copies of the five crate folders the patch touches and of `Cargo.toml` and `Cargo.lock`. Creating it takes seconds and about 3 MB. Save the script below as `mirror.py` outside the repo. I ran the script and `patch`; I did **not** run cargo or `repo tools exec`.

```python
"""usage: python3 -I mirror.py <live repo> <new empty directory>"""
import os,shutil,sys
live,out=map(os.path.abspath,sys.argv[1:3])
assert not out.startswith(live+os.sep) and not os.path.exists(out)
base="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/"
copies=[base+name for name in ["📜️engine-history","⚙️engine","🛬️engine-follow","🔄️engine-refresh","🏃️daemon"]]
real={""}
for copy in copies:
    parts=copy.split("/")
    real|={"/".join(parts[:n]) for n in range(1,len(parts))}
for folder in sorted(real,key=len):
    os.makedirs(os.path.join(out,folder),exist_ok=True)
    for name in os.listdir(os.path.join(live,folder)):
        path=f"{folder}/{name}" if folder else name
        if path in real or path in copies or (not folder and name in (".git",".cache","target")): continue
        if not folder and name in ("Cargo.toml","Cargo.lock"): shutil.copy(os.path.join(live,path),os.path.join(out,path))
        else: os.symlink(os.path.join(live,path),os.path.join(out,path))
for copy in copies:
    shutil.copytree(os.path.join(live,copy),os.path.join(out,copy),symlinks=True)
```

Set up:

```sh
S=/private/tmp/sync-mirror
python3 -I mirror.py /Users/ueli/Documents/semio "$S/tree"
patch -p1 -d "$S/tree" < "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/sync-backlog-1222.patch"
```

The new and adapted tests:

```sh
repo tools exec --cwd="$S/tree" cargo -- --config 'build.rustc-wrapper=""' --config "build.build-dir=\"$S/build\"" \
  test --offline --locked -j 2 --target-dir "$S/target" \
  -p semio-framework-replica-engine-history -p semio-framework-replica-engine -p semio-framework-replica-daemon \
  --lib --test scenarios -- the_index_equals stored_hashes_skip a_new_file_is_applied a_rename_whose an_old_file_is_applied fake_clock
```

The complete tests of the changed crates and of the crates that depend on them (required before rollout):

```sh
repo tools exec --cwd="$S/tree" cargo -- --config 'build.rustc-wrapper=""' --config "build.build-dir=\"$S/build\"" \
  test --offline --locked -j 2 --target-dir "$S/target" \
  -p semio-framework-replica-engine-history -p semio-framework-replica-engine -p semio-framework-replica-engine-follow \
  -p semio-framework-replica-engine-refresh -p semio-framework-replica-daemon -p semio-framework-replica-verify-verbs \
  -p semio-framework-replica-join-verbs -p semio-framework-repo-cli-replica-verbs -p semio-framework-repo-cli-replica-verbs-conformance
```

- `repo tools exec` makes the run wait for memory. The empty wrapper and the own build and target folders keep it away from the shared compiler cache.
- The first run compiles the dependencies from scratch into `$S`. Remove `$S` afterwards; `rm -rf` removes the links, not their targets.

## Roll out and back
1. Tests pass in the mirror.
2. From the repo root: `patch -p1 --dry-run < <patch>`, then `patch -p1 < <patch>` in one go, so no machine builds a half change. Use `patch`, not `git apply`: the project forbids git commands that change the tree. The files replicate to every machine at once.
3. Rebuild and publish the native `repo` the usual way. I did not trace how the native daemon picks up new code; check that before relying on it.
4. Verify on g1-m15: `sample <pid> 5` shows no `stored_shas`, `state.ckp` is saved much more often, and the incoming queue falls.

Back: `patch -R -p1 < <patch>`, then rebuild and publish again. If someone edited one of the files meanwhile, revert the rejected hunks by hand; never `git checkout` or `restore`. Nothing new is persisted, so no state needs cleaning.

## Still to do (not in the patch)
- **Walk bound (cause 3).** Simply shrinking the batch is unsafe: `burst_members` and probably the delete breaker judge one pass at a time. Move those guards to a time window first, then give the live walk a time bound.
- **Same index for the other full reads:** `path_journal`, `history_holds`, `stored_put_paths` each still read the whole journal, so publish passes stay slower than they need to be.
- `⚙️engine/📚️history/🦀️.rs` (a streaming `scan_store`, dated 12-20) is not wired to any module I found; someone may have work in progress there.

## Action now
The project documents none for a slow backlog. The `apply-stall` guard (README) does not fire, because the queue size changes. The `repo replica confirm` lines in `status` concern held puts and deletes, not this backlog; do not run them for it. A restart is not recommended: it cures none of the causes. Expect some relief when the verification walk ends; I could not tell how far it is.

## Not determined
- Files applied per turn (the daemon's `applied` notices are not in a log I found).
- How long the walk still needs, and what caused the three `journal` failures around 06:48.
- Why so many files are written to the store during the walk although g1-m15 has published few events since 07:00 (events are appended at the end of a pass, so some may still be pending).
- Effect of the build load on NFS latency. `fs_usage` needs root and was not used.

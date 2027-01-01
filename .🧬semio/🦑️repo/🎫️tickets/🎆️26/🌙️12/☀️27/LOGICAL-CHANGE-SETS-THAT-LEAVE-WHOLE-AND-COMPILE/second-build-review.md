# 🔍️ Review of the joined second build (read only, 1 January 2027)

Text: `second-build-check-6-folder` against `speed-keys-2-new-folder`. Nothing was compiled or run. No stage was changed. Paths below are under `🔨️modules/🤝️shared-worktree/🔁️replica/` unless said otherwise.

## 1. Compile errors

Read: I found no certain compile error.

Checked by reading: new signatures and their callers (`holds_published_bytes`, `checkpoint_of`, `Rows::of`, `Snapshot`, `keep_failed`, `Shelf`, `read_round`), the removed `Table::columns`, the new `#[path]` and `include_str!` targets, the crate dependencies, `Send` for the new `Snapshot` content, the borrows in `publish_pass`, `forget_old_objects`, `checkpoint_of` and the daemon step, and the helpers used by the new tests. `env::remove_var` is safe here (`repo-cli-replica-verbs` is edition 2021). No new `unsafe extern`.

Warnings (lints are `warn` in the workspace, so only an error under `-D warnings`):
- `📒️journal/🔭️rounds/🦀️.rs` lines 11, 32, 53, 54, 68, 101: `unused_qualifications`, because `Cursor` and `Spans` are now imported. Write `Cursor` instead of `crate::event::Cursor` and `Spans` instead of `crate::read::Spans`. For example line 11: `pub type Read = (String, Option<Cursor>, Result<Spans, Error>);`

## 2. Behaviour: own unsent text

The drift audit (`🔄️engine-refresh/🔭️drift/🦀️.rs` lines 56 to 72) is unchanged and was not touched by the "own lines" part. It never asks whether a journal has the bytes on disk. It replaces a file when: register row equals head, bytes differ, not queued, not touched or hot, not in `kept_edits`, `echo_held`, `echo_restores` or `held_edits`, and older than 900 s. The old text goes under `.cache/f/lost`. The file itself loses the lines.

### Sequence A: a file held by the first start (certain by reading)
1. Machine b has applied the head of `f` (register row = head). Somebody adds lines; they are never sent.
2. The new program starts. `f` goes on the first-start list (`old-unsent`).
3. The walk reaches `f`: publish line 568 `held.get(path) ... continue`. No `report.retry`, so `f` is not in `touched`.
4. After 900 s the drift audit looks at `f`: `keep_lost`, `restore_later`.
5. The next follow turn takes the `restoring` branch and writes the head over `f`, without asking `unpublished`.

The same holds for every publish exit that says `continue` without `retry`: `old-dated` with a row, a private key, a conflict hold. `unchecked` and the first-start list are not asked by the audit.

### Sequence B: a kept edit after a restart (certain by reading)
1. b's own lines clash with a peer version. Follow holds them (`keep_local`): row = head, `kept_edits[f] = mtime`.
2. The daemon restarts. `kept_edits` lives in memory only; only `kept_marks` is saved, and the audit does not read it.
3. If `f` is not sent before the audit looks (first turn: `drift_audit_starved(None)` is true, and the walk has only just started), the audit writes the head over `f`.

Step 3 needs a due cycle (more than 1 h since the last one) and no `recent`/`sweep` hint that puts `f` in `touched` first. I did not check what those hints list after a restart.

### Sequence C: the ring takes in unsent text (certain by reading, more steps)
1. b edits `f`. The publish pass reaches line 780: `rings.of(path, held)`, `rings.of(path, sha)`. Then the store refuses the blob (now kept going by `keep_failed`), or the put is refused as stale.
2. A peer publishes a version that cannot be merged. `learn_heads` calls `rings.of(path, manifest head)`, which pushes b's unsent hash into the ring.
3. Follow holds b's text (good).
4. The audit: `is_stale_copy` is true, so `waiting` is false and the age is "infinite". `kept_edits`, `touched` and the queue no longer protect. The head is written over `f`.

### Fix (one place covers A, B and C)
In the drift audit, before `keep_lost`: hash the file and, if `!self.event_knows(&sum)`, count it as `pending` and continue. Note: the test `the_drift_audit_restores_a_diverged_file_of_an_idle_replica_and_never_a_pending_or_fresh_edit` (engine tests, line 5141) expects unknown bytes to be restored after 900 s. That rule contradicts "own unsent text stays" and the test must change with it. Also better: do not call `rings.of(path, sha)` for content that is not yet appended.
Test first: the scenario of `an_open_rebaseline_ends_without_replacing...`, then `time` + 1 h, `drift_step` with `&|_| false`, and assert that the files are unchanged.

### Other places that can still replace own text (all older than this build)
- `follow::put` in the `restoring` branch replaces whatever the file holds now. Lines typed between a publish verdict (`restore_later`) and the next follow turn are replaced (kept under `lost`). `resume_recorded_restores` checks the hash only at start.
- The publish verdicts `hold`, `deleted`, `clash-head-stays`, `stale_writer_holds` and `stale_by_stamp` replace an unsent file by design (with `lost` copy and finding). `stale_by_stamp` also hits a copy that kept an old mtime (`cp -p`, unpacking).
- "Published" means "any event of any path". An own unsent file equal to some published content (empty file, template copy, undo to an old version) can be removed by the compare sweep or by a set delete, or replaced by a head when no version was applied.
- `retire_blockers` removes an unsent file where a peer makes a folder of that name (copy kept).
- Torn files: `restore_torn` only acts on an all-NUL file of the recorded size. The new `keep_failed` around it changes no verdict.

## 3. Where the parts meet

- Old deletions with lean save: no conflict. Only loose `.git/objects` delete rows leave both maps; the proof counts live rows only.
- Old deletions with the first-start list: none. The list skips `.git/`.
- A forgotten object that an old put brings back is written again (intended and tested).
- `event_knows` while the publish pass holds `journal_index`: fine. It uses its own `RefCell`; `history::knows` does not call back.
- But `shas_cache` is now a second full journal index (32 bytes per event) beside `journal_index`, and `journalIndexBytes` does not bound it. It is still smaller than the old set of strings.
- Reading rhythm with fold: a dropped read (`used != cursor`) or a `pending` slice is read again, because the flat head stays ahead of the cursor. Capped origins stay in `again`. I found no loss.
- A flat head that lags its journal delays that origin by up to 60 s.
- `return_freed_memory` re-executes the process in `run::run`. A test that calls the verb through `run::run` on macOS would restart the test binary. I found no such test.

## 4. Doubts and not looked at

- Not compiled. Type inference in long closures can still surprise.
- Old tests that expect `publish_paths` to fail on one store fault would now get `Ok`. I did not search them all.
- Not read: TypeScript twins, `maxActiveLines` limits of the source boundary, schema validation tests, the git verbs, the engine-sets gate beyond the base rule, the memory bound of the new persist test.
- The rhythm vectors were followed by eye only in part; they agree where followed.

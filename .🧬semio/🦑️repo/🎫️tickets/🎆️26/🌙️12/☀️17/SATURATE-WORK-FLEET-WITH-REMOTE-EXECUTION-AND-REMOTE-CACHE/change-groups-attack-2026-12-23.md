# Attack on the change-groups design (23 December)

Read-only, from code; nothing run. `R/` = `shared-worktree/🔁️replica/`, `pub` = `R/🔄️engine-refresh/📮️publish/🦀️.rs`, `daemon` = `R/🏃️daemon/🦀️.rs`, `holds` = `R/🛬️engine-follow/🔒️holds/🦀️.rs`.

## A. Blockers

**A1. Release is not atomic for the daemon: one group leaves in pieces.** A held path is not retried, it is skipped (`pub:554` `continue`), and `conflicted()` re-reads the whole log for every path (`holds:24-40`). Sequence: writes of a, b, c wake a pass; the resolved rows land while it runs; a (checked before) is skipped, b and c (checked after) publish as a set of 2; a follows later. Without that race the split still comes from: the hot set, 200 keys by cursor, firing between release and hint intake (`daemon:520-530`); `publish_window`, 256 paths wrapping by path order, when other work is pending (`daemon:362,498`); the walk in chunks of 2000 (`daemon:548`). `set_plan` leaves a whole call unmarked above 256 files (`🎣️tiers/🦀️.rs:516`), so a group plus a busy tree gets no mark at all. Step 1 ran on an idle scratch daemon.
Fix: next binary reads the open holds once per pass and publishes a group's members in one call of their own. Until then call §3 best effort: after release read the own journal and record `split` when the members do not share one set id.

**A2. Per-file gates drop single members after release; the rest leaves.**
- Churn: the 5th changed stamp of a path within 60 s holds it 30 s, doubling to 600 s (`📁️filesystem/👁️watch-policy/🦀️.rs:176-193`), and it runs before the hold check. Hits manifests, `Cargo.lock`, resumed publishes.
- Module hold, blind-put or history hold, content-check retry: `pub` retries that path only.
- Deletes: `delete_blocks` retries one delete; the delete breaker (1000 per 60 s, all sources) drops all deletes while the puts go out (`pub:897-908`).
- Stale-writer, merge and clash verdicts after an incoming put: one member is replaced by the head (`pub:759-779`), or merged and then published unchecked (`pub:743-753`).
Fix: next binary: any member refused means no member leaves. Today: before release refuse paths with 4 or more changes in the last minute; after release report the split.

**A3. `change undo` from another machine is destroyed by the burst guard.** Undo writes older content over the applied head: 3 or more files within 2 s, standing `behind`, head of a foreign origin, not this writer's own last publish (`pub:222-256`, `KeptClashPolicy` `own-only`). `pub` moves the bytes to `lost/` and restores the head; the `revert` flag is not consulted there. The same happens to `--anyway` with an earlier version, and to abort after a split publish.
Fix: undo writes a covering revert intent AND the burst check honours it (next binary). Until then: undo only on the origin that published the group, or files more than 2 s apart and not as one set.

**A4. The check tests the wrong tree.** §5 runs on live + stage. Live holds this machine's unpublished and held files. Vectors replication 15:14 and remodel-testkit: the exporting file or feature exists locally, the check passes, receivers break.
Fix: check the published view (register/manifest content) + group; local-only differences are reported as missing members.

**A5. The 120 s expiry sends half changes anyway.** Gaps in the vectors: raster 14 min, draw 23 min, svg 28 min, replication 7.5 h, testkit never. All leave after 120 s with a finding: invariant 1 is false by design.
Fix: no expiry for a broken reference. Wait, name it, and let the author use `publish --anyway`; unrelated files are not blocked.

## B. High

**B1. The hold is keyed by path, last row wins** (`holds:29-33`, TS `📣️conflicts/🔒️holds/🟦️.ts:29-33`).
- The apply side appends `held:false` rows of reason `set` or `stale-base` (`R/🛬️engine-follow/🧳️sets/🦀️.rs:79`, `🦀️.rs:355`): a member is silently unheld mid-publish.
- Two publishers: A holds p, B holds p, B releases; p is open nowhere and leaves while A still writes.
- Opted-in worktree: the group row replaces a real `diverged` hold, release publishes over the unresolved conflict; a `diverged` row arriving during the hold survives the release and keeps one member back forever.
Fix: a machine-wide group lock and refuse any path that already has an open row or is in an unfinished group; re-check all rows just before release; next binary folds holds per (path, id), or uses its own `groups/held` file.

**B2. Concurrent appends can tear rows.** Rust writes a row with `writeln!` of a JSON value to an unbuffered file (`holds:16-21`): many syscalls per row. A TS append interleaves, both parsers skip bad lines, a held or resolved row vanishes (early publish, or held forever). A crash inside the group's write glues the next row to the torn one.
Fix: separate hold file for groups; start every write with a newline after a torn tail; daemon formats then writes once.

**B3. Crash points of §3.**
1. During held append: torn row (B2).
2. During file writes: half a change in live, held with no expiry. Local builds use it (the §4 cut does not look at groups). Every later edit by anyone to those paths stays unpublished; Rust reports nothing. `abort` writing bases, or `publish` rewriting the stage, destroys those later edits.
3. After the hash check: an incoming put (apply ignores holds) before release makes the group leave with foreign or merged bytes, or without that member.
4. After the resolved rows, before deletes: puts leave, deletes never do; no held row marks it as interrupted.
5. Before the hint: harmless in delay, but the walk or hot set publishes it in pieces (A1).
Fix: journal the phase in `groups/events.jsonl` before each step; resume/abort compare each file with written, base and current and leave anything else; delete files before releasing (a missing file is not covered by the hold, so write an intent and re-run; or accept and record the split); daemon start or the sidecar reports unfinished groups.

**B4. The consistent cut sees only marked, successful set commits.** `set-applying` is written only by `commit_set` (`R/🧳️engine-sets/🦀️.rs:172`). Release, abandon (300 s), horizon (900 s), conflicting members, unmarked rounds and A1 splits apply file by file with no row. The m11 torn-apply vector (same set, two minutes apart) is therefore not detected. Conversely a daemon killed mid-commit leaves an open row for good (no recovery): every build on that machine refuses forever.
Fix: use the apply-side live cut over all applies or re-hash inputs after sealing; an open row older than the daemon start is a finding, not a wait.

## C. Medium and low

- **Read cost.** Rust parses the whole log per changed path; it is never rotated (today 75 KB, 168 rows: 131 `set`, 37 `stale-base`). Each 256-file group adds about 200 KB; a 2000-path walk chunk would then parse hundreds of MB. Fix: separate file holding open holds only, rewritten by rename.
- **Other readers.** `replica conflicts` lists the shared ledger, so no confusion there; no status, health or divergence reader found. But `conflicts --resolve <member>` accepts a group row, says "queued" and does nothing (`holds` row hlc never equals the head; `R/🛬️engine-follow/🦀️.rs:243-268`). TS emits `conflict-open` per held path (`R/🟦️.ts:3017`), Rust nothing. Fix: refuse resolve for `change-group` rows and name `change abort`.
- **Vectors not covered now.** Tug-of-war (plain edits, no group, so §5's earlier-version flag never runs), lowpoly and m13 (hand edits; m13 is 1458 files, over the 256 limit), svg/draw/raster/testkit unless the author used the verbs. The "now" column of §1 should say so.
- **§6 simultaneous pair** is detected only by receiver promotion, after both landed; acceptable, but invariant 1 should be worded per group.

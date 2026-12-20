# Replica follow throughput: a backlog of unchanged puts

## Cause (measured and read)
- Live laps (`repo fleet mesh call g1-m13 log`, 2026-12-20 16:00): `follow=25.7-52.1 s` per turn for `Applied 58-309 change(s)`, i.e. 0.1-0.5 s per path (g1-m14: 8.4 s for ~500). The turn is dominated by `follow`, not by journal read (a background reader thread) nor publish.
- `put` (`🛬️engine-follow/🦀️.rs`) had no case for "the incoming row has the content, size and mode the register already holds and the file on disk is that version". `differs_within` answered "not different", the code fell through to the generic install: stat of the blob on the NFS store, `copy_verified` (open, read, hash over NFS, write a local temporary, `Sync::Yes` flush), mode, rename, directory durability note, new mtime. Per event that is about 6 NFS round trips plus one flush on an overloaded server (g1-server), which matches 0.1-0.5 s.
- m04 published ~189,000 blind puts, 121,908 of 122,074 paths equal to the previous head: nearly every queued row was this case.
- `stage_ahead` (16 workers, 256 MB, 1024 rows) skips a path whose file already has the incoming length, so these rows were never staged ahead either: every one ran the serial copy in `put`.
- Refuted: several events of one path are already collapsed (the queue is a set of paths, the manifest keeps one head per path, `stage_ahead` and the apply read the head only); blob reads of changed paths already run concurrently and bounded (`stageWorkers` 16, `stageBytes` 256 MB); the follow plan is cached (`follow_plan`) and `select_behind` is one bounded-heap pass of the queue per plan, not per turn; the change-set gate `state_of` still stats each member blob (not hit by blind single puts; residual).

## Fix
`settles_unchanged` in `🛬️engine-follow/🦀️.rs`, used by `put` right after the target is known to be a non-directory and the path is not an echo restore: when the register row is a put with the same sha256, bytes and (unless modeless) executable bit as the incoming one and `!differs_within(target, known, chunkBytes)` (the stat stamp is trusted, a racy or unstamped row is hashed on the local disk), the row is learned at the new head (`learn`, `note_echo`) and returns `Applied`. No blob read, no temporary, no flush, no rename; the file keeps its mtime.
Guards untouched: stale-put holds and lineage run at fold time before the queue; a locally edited file, a different mode, a missing file, an echo restore and any content change take the old path unchanged (base guard, lost copies, merges, holds); set members are gated before; deletes, cancellation and the slice per turn are not touched.

## Tests (new)
- `⚙️engine/🧪️tests/⏱️unchanged-backlog.rs` with shared vector `🧫️fixtures/⏱️unchanged-backlog.json` and the independent Python oracle `⏱️unchanged-backlog.py` (events, queue rows, files that must be written, tree digest; `python3 -I ⏱️unchanged-backlog.py` checks the fixture).
  1. The blobs of the unchanged content are removed from the store (a store read is impossible): 400 paths x 25 republished rounds = 10,000 events, 20 paths end on new content. Asserts one queue row per path, drained within `maxTurns`, no `blob-missing` fault, exactly 20 `install` mutations (files written), same tree digest as the oracle, unchanged files keep their mtime.
  2. Same with blobs present: still exactly 20 files written.
- Before the fix: test 2 failed with `left: 400, right: 20` (every path rewritten), test 1 never drained (`the backlog did not drain within maxTurns`).

## Results
- Unchanged-backlog (10,000 events, 400 paths): before the fix 400 files written instead of 20 (blobs present) and the backlog never drained with the blobs gone; after: 20 files written, 0 store reads, drained in the fixture's turn bound; both tests pass (4.2 s in release, local disk).
- Engine suite on the live tree: the whole `scenarios` target ran 190 pass / 2 fail once, then 12-13 fails in later runs while the publish agent edited the same crates. The same 13 names rerun with the settle shortcut compiled out and compiled in give the same result (12 pass, 1 fail: `every_scenario_reaches_the_expected_trees`, fails with and without my change, not examined: publish side). Not rerun on the final tree by me (coordinator does).
- Set stall (second case, see below): test `a_ready_change_set_commits_whatever_the_slice_and_the_ordinary_files_apply_in_the_same_turns` failed before (25 paths still queued, set never committed) and passes after; `set-backlog` fresh/aged cases pass (59 turns of 60 under heavy host load, 24-26 on an idle host; the margin is load sensitive).

## Second case: a ready change set stalls a nearly current worker
Cause (confirmed live by the coordinator: all six workers resumed right after the 900 s horizon): `gate_sets` judged the set (stat of every blob on NFS, hash of every target) and then required `!spent()` (half the slice) before committing; a 38-member set takes longer than 250 ms, so the judgement was thrown away every turn until `SET_HORIZON_SECONDS`.
Fix (`🛬️engine-follow/🧳️sets/🦀️.rs`): the first ready set of a turn always lands (`turn.committed.is_empty() || !spent()`), a stop request ends the judgement between two members (cancellation), and each blob is read once and hashed in memory instead of hash-then-read (half the NFS reads). Sets stay atomic (`commit_set` unchanged); ordinary paths still get half the slice after the gate (the apply loop only stops once the slice and half of it are spent). The JS twin `🧳️change-sets/🚦️gate/🟦️.ts` has no time budget in the gate (the caller passes `deferred`), so it has no such stall; untouched.
Test: `⏱️set-backlog.rs` (second test), fixture `🧫️fixtures/⏱️set-stall.json`, oracle `⏱️set-stall.py`; a 1 ms slice stands for a store whose judgement outlasts half the slice (38 x 256 KiB members), set must commit within `setTurns` and all 30 ordinary files apply.


## Residual risk
- Not measured on a real NFS mount or a real worker (workers are read-only, no restart or rebaseline was done): the NFS cost per event is derived from the live laps and the code path, the local test proves zero store reads and zero writes for unchanged rows. The fleet picks the fix up only when the native daemons run the new build.
- Content-changed rows of the same size are still not staged ahead (`stage_ahead` skips equal lengths) and run the serial copy; set members still stat their blob on the store each turn.
- `put` still does `align_spelling` and a few local `lstat`s per row: local disk only.

## Files touched
- `🛬️engine-follow/🦀️.rs` (settles_unchanged, put)
- `🛬️engine-follow/🧳️sets/🦀️.rs` (gate_sets)
- `⚙️engine/📦️packages/🦀️rust/Cargo.toml` (test target unchanged-backlog)
- `⚙️engine/🧪️tests/⏱️unchanged-backlog.rs`, `⏱️unchanged-backlog.py`, `🧫️fixtures/⏱️unchanged-backlog.json`
- `⚙️engine/🧪️tests/⏱️set-backlog.rs` (second test), `⏱️set-stall.py`, `🧫️fixtures/⏱️set-stall.json`
(all below `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/`)

## Rerun
`cd <engine crate>/📦️packages/🦀️rust && RUSTC=rustc CARGO_BUILD_RUSTC=rustc RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=/Users/ueli/.cache/semio/fleet-opt-check cargo test --offline --release --test unchanged-backlog --test set-backlog`; oracles: `python3 -I ⚙️engine/🧪️tests/⏱️unchanged-backlog.py` and `⏱️set-stall.py`.

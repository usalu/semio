# ⏪️ Stale Reverts of Source Files (2026-12-15 10:12)

## Finding
The `repo` reinstall (and so every `repo cargo`) failed one compile error at a time, each in a file whose content was an **exact copy of an older commit**. The newer definitions in HEAD had been rolled back:
- `semio-framework-replica-native` `build.rs` was missing its build-dependencies;
- `replay_previous` (book load) and `write_checkpoint_kept` (state checkpoint) were missing;
- the `released` field was missing in the borrow receipt;
- the `pub mod boundary` mount was missing in `repo-limits-command`.

Detector (read-only, no modifying git command): for every `*.rs` / `Cargo.toml` that differs from HEAD, compare `git hash-object` with the blobs of the last 30 commits.

- 128 files matched an older commit exactly, most of them commit 772 (HEAD~1).
- 117 are source files (the rest are ticket files).

## Repair
- **Restored 94 files** to their HEAD content, writing each file's bytes from `git show HEAD:<path>`. A file was restored only if its live blob still equaled HEAD~1 at write time, so no peer work is lost. The list is in `stale-reverts-restored-1012.txt`.
- **Skipped 10** that match commits older than HEAD~1. They need a human or owning-session decision.
- **Left 13** that HEAD deleted but that reappeared live, listed in `stale-reverts-resurrected-1012.txt`. Deleting them is riskier.
- Hand fixes, which now match HEAD or the TS twins:
  - `replica/🔄️native/📦️packages/🦀️rust/Cargo.toml` (build-dependencies)
  - `replica/📇️book/📥️load/🦀️.rs`
  - `replica/💾️state/📸️checkpoint/🦀️.rs`
  - `host-capacity/🎫️gate/📜️receipt/🤝️borrow/🦀️.rs`
  - `🚧️limits/⌨️command/🦀️.rs`

## Root-cause hypothesis
A machine whose replica copy was behind wrote its older files back over the shared worktree (last-writer-wins after reconnecting). That reverted files edited in commit 773. The replica should refuse to push a file whose base is older than the version it would overwrite, and should report the conflict instead.

## Long-term
- The replica should track a base version per file (a version vector or the last known blob) and reject stale writes.
- A `repo doctor` check should run the detector above and report "file equals an older commit than HEAD".

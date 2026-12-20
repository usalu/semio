# Mass stale revert on December 19 at 11:49

## What happened
Between 11:48:30 and 11:52 CET, 3,150 tracked files in `🧰️framework`, `🌎️hub` and `✏️s` were rewritten on this machine.
- **No local cause found:** the mesh gate log for that window shows only `ping` and `status`, so no local verb wrote them. They most likely came in through the replica from a machine whose worktree was stale; the replica resolves conflicts last-writer-wins.
- **Comparison with HEAD:**
  - 566 files equal HEAD.
  - 706 files equal a blob from an **older** commit (found in the last 300 commits' raw diffs) rather than HEAD, so they had been reverted.
  - 1,877 files differ from HEAD and match no recent blob. They may be genuine uncommitted edits or uncommitted stale copies; they cannot be told apart from git alone.

## Symptoms it caused
- **Step crate:** `semio-framework-job-context-step` mounted the job root (`../../../../🦀️.rs`), giving unresolved imports.
- **Native build:** `🪶️extent/🟦️.ts` lost `nativeImageBackingPhysicalBytesV1`, and the boot exited with code 75 ("source edited while loading").

## Repair
- **Restore:** every file whose content still matched the older blob and whose mtime was still inside the 11:48:30–11:52 window (so no one had edited it since) was rewritten with its HEAD content. That was 706 files, listed in `stale-revert-1149-restored.txt`.
- **No git writes:** content was read with `git show HEAD:<path>`; no git command modified the tree.
- **Backup:** the replaced copies were kept for the session in the scratchpad.

## Second pass (whole tree)
- **Why:** the first pass scanned only `🧰️framework`, `🌎️hub` and `✏️s`, and matched only blobs in the last 300 commits. The root `📜️script.ts` was also reverted, to a commit-774-era copy, so the boot failed with `residentGrantMegabytesV1 is not a function`.
- **Scope:** the second pass walked every HEAD file still in the window (2,624; the index is damaged, so HEAD's tree was used).
- **Classification:** a file counts as stale when its live blob already exists in the local object store (`git cat-file --batch-check`), meaning it was committed before; nobody stages here, so that is older content.
- **Result:** 612 equal HEAD; 1,447 stale files restored to HEAD (appended to `stale-revert-1149-restored.txt`); 565 match no known blob and were left unchanged (`stale-revert-1149-unknown.txt`).

## Long-term fix needed (replica)
- **Reject stale writes:** a replica write must carry the base version it was derived from, and the receiver must refuse it when its own version is newer (a causality check), instead of last-writer-wins on wall-clock arrival.
- **Report mass rewrites:** a burst of more than about 100 incoming rewrites to older committed content should be quarantined and reported, not applied.

# Test commits in the real repository, 22 December

Stress tests of the replica (`🌪️sweep.ts`, `🌪️chaos.py`), started by an agent of this session, committed on the real branch `🐙ueli/⛳wip`:

| Commit | Time | Content |
|---|---|---|
| 46fe439d90a c1-b25b | 16:45:48 | 6,573 files, whatever the index held |
| 0638a782c0d c1-a1e0 | 16:46:31 | empty |
| 7c2d6fc97ac c1-b25b | 19:27:34 | empty |
| e8a71688ce4 c1-a1e0 | 19:28:00 | empty |
| a3a7e9f8582 c1-4858 | 19:31:58 | empty |

Author of all: `t <t@example.test>`. By the local record none was pushed; the last own commit is f7277870b18 (781, 03:05). The processes were ended at 19:48. Nothing in `.git` was repaired: that is for the user. Cause and everything else the runs may have written: with a3eb3d2cd73e5406e.

## Cause, writes and runs (a3eb3d, read only, 22 December 19:50)

### 1. Why a test from a copy reached the real repository

- The Bun test preload (`🏃️process/🧪️testing/🟨️bun/🧹️scratch`) set `TMPDIR` to `<checkout>/.cache/scratch/<pid>-process-*/`, also for a test started from a copy (it resolves through the copy's symlinks).
- `🌪️harness.ts` builds its fleet below `tmpdir()`, so inside the real checkout.
- With the turn 2 change that never shares `.git` (only in the copy), the joined members `g1-m01` and `g1-m02` had no `.git` (checked on disk). Git with `cwd` = member walked up into the real repository.
- No `GIT_DIR`, `GIT_WORK_TREE` or `GIT_INDEX_FILE` was inherited.

### 2. What could be written

| Step | Effect on the real repository |
|---|---|
| `commit` (`🌪️harness.ts:217`) | the five commits; the first took the index as it was, stale: none of its modified files equals the worktree, its 1,968 added files no longer exist |
| `add` (`:212`) | refused, ignored path |
| `rm --cached` (`:213`) | no match |
| `reset -q -- <path>` (`:214`), `status` (`:215`) | index rewritten |
| `write-tree` (`:302`, `🌪️chaos.py`) | tree objects, pack times refreshed |
| `fsck` | reads |

Moved: `refs/heads/🐙ueli/⛳wip`, its reflog, `COMMIT_EDITMSG`. `packed-refs` and the stash are untouched. No step can change or delete a file of the real worktree: all file calls are below the fleet folder and none of these Git commands writes working files. `🌪️sweep.ts` wrote its seed files into the ticket `26/11/09` through the copy's symlink (deleted).

### 3. Runs

| Run (copy) | Time | Commits |
|---|---|---|
| `every.sh` (copy with the patches), with `chaos.ts` and `sweep.ts` | 16:40 to before 17:36 | 16:45, 16:46 |
| `full.sh` (copies without and with) | 18:28 to 19:50 | 19:27 to 19:31; `sweep.ts` children outlived the 600 s limit |

Both started by agent a3eb3d.

### Guard

- In the live tree: the preload drops every inherited `GIT_*` and sets `GIT_CEILING_DIRECTORIES` above each scratch folder; the product calls that did not name their repository now do (`namedRepositoryV1`, test `🌿️git/🧪️tests/🛡️named-repository`). Both tests are red without the guard, with a decoy repository only.
- In a3eb3d's copy, to come after the save pause: test helper `scopedGitV1` with Python and Rust twins, a law over unnamed Git starts with its open list, and the ceiling for Cargo runs.
- Leftovers removed: 16 `chaos-*` folders in `.cache/scratch`; `full.sh` and `every.sh` now end their whole process group.

## Rust: one helper for every crate (patches, not compiled)

Apply `lost-restored/real-git-guard-rust-refusal.patch`, then `lost-restored/real-git-guard-rust-helper.patch`.

- The helper is `🌿️git/🧪️tests/🛡️scoped-git/🦀️.rs`, included with `#[path]` by every Rust test module that starts git (no manifest or lock change). `scoped` is the normal case, `repositoryless` covers `merge-file`, `show-index`, `--version` and reading the global configuration, `observed` covers the one measuring test that lists a real checkout.
- The law `named-starts` refuses any other `Command::new("git")` in a Rust test file or inline test module, also one that names a repository. Run on a copy: 3 of 3 pass; one added helper of its own turns it red.
- With the turn-2 patches: the second of the two to be applied leaves out the daemon's `📮️.rs` (`--exclude='*🏃️daemon/🧪️tests/📮️.rs'`), which turn 2 deletes; if the helper patch went first, delete that file by hand.
- Open: compile and the red/green run of the refusal with the decoy. The scenario ban stays.

# Review of `sync-backlog-1222.patch` (2026-12-22)

Read only. Nothing applied to the tree, nothing built, no test run. The corrections below are in the ticket patch: it passes `git apply --check` on the live tree and `rustfmt` parses its Rust files.

## Verdict
- **Testing in the mirror: GO.**
- **Rollout to the fleet: NO-GO yet.** It needs (1) the full tests of the replica crates, not only the four named ones, and (2) one test each for the two plan corrections, which have none.

I found no new way to lose or revert work from the patch as written. I found two new ways to leave a tree torn or stale indefinitely (plan starvation), corrected below.

## Hash index

### What a wrong answer does
| Where | Index misses a hash the store has | Index keeps a hash the store no longer has |
|---|---|---|
| Publish (`by_others`, only when the blob already existed) | Stale content can pass the guards and be published as a new event: **reverts others' work fleet-wide** (bytes stay in history) | Three guards re-check with a full read, so nothing happens. `jump_leftover` holds the local edit back, copy under `lost/` |
| Apply (`event_knows`, only for a file with no applied row) | Conflict, the local file stays | An unpublished local file is replaced, copy under `lost/` |

### When it can be wrong
| Case | Verdict |
|---|---|
| Same length, mtime, ctime and inode after a rewrite | Harmless in practice: only an append repair rewrites in place, and it would have to restore the exact length within one timestamp tick of a read |
| Attributes up to 1 s stale on a sealed segment | Harmless: the current code has the same race between its read and its use. The fleet mounts set `acregmax=1` (macOS) and `actimeo=1,lookupcache=none` (Linux), README lines 624-625 |
| A mount with default options (`acregmax=60`) | Late bytes in a sealed segment missed for up to 60 s. `repo replica doctor` reports such a mount; fix the mount |
| Windows | Stamp is length and mtime only. SMB client caches are disabled by the mount plan. Attribute caching of the Windows NFS 3 client: not established |
| Torn last line | Harmless: the completed line changes the length |
| A read that catches a partly written region (zeros) whose completion keeps length and timestamp | **Needed a change**, because the miss would last until restart. A segment with a line that is no JSON now keeps no stamp and is read again |
| Compaction, removed segment, removed origin | Harmless: forgotten, as a full read would; moved events are in a changed or new file |
| Listing, open or decode error | Harmless: known hashes are kept |
| Restart | Harmless: in memory only, everything is read |

The added line check costs one re-read per refresh of each segment that holds a permanently corrupt line. I did not count such lines in the store.

## New events ahead of the plan
| Risk | Verdict |
|---|---|
| Older content of a path applied after newer | Harmless: the manifest holds only the newest event per path |
| Delete against put, rename halves | Harmless: both come from one publish and keep their relative `apply_key` order; splits across folds happen today too |
| Sets torn | No new way found: the gate is unchanged, set marks arrive with the events, held members are now re-admitted. A waiting set is now judged every turn, not once per plan; if it has a conflicting member, `conflict-detected` may be appended each turn (dedup not checked) |
| **Skipped paths never retried** | **Needed a change.** A skipped path leaves the plan and returns only when the plan is empty. With arrivals it never is. Sequence: a rename arrives; the put is skipped (blob not yet readable), the delete applies; more events keep arriving. The file stays missing on this machine for as long as they do. Today it returns after one pass over the plan |
| **Old files starve** | **Needed a change.** If arrivals are as fast as the apply, newest first never reaches old entries, or whole later lanes (non-source files, `.git/refs`). The stale file is not published (unchanged), but an edit of it is held until the queued head applies, so that work does not reach anyone |

### Corrections in the patch
- The plan is carried for at most 10 minutes (`PLAN_MILLISECONDS`), then ranked again from the start, which retries skipped paths.
- When arrivals were admitted, the 8 longest waiting paths that are not stuck (`OLDEST_PATHS`) follow the first entry of the plan.
- New field `Replica::follow_ranked_ms`, new function `follow::oldest`.

The second changes the order within a turn, so the existing apply-order and set tests must run. The first newly arrived file is still first, as `a_new_file_is_applied_before_the_old_backlog` expects.

## Larger apply share
Harmless.
- A turn grows by at most 20 s, about 15 % on a 150 s turn, so own edits are published that much later.
- A peer's content cannot replace an unpublished local edit: the base guard requires published bytes and raises a conflict instead.
- An edit published later gets a later hlc and wins over a peer's edit written in between. That is today's behaviour with a slightly wider window.
- Short turns keep the 500 ms slice.

## Not checked
Compilation; the TypeScript twin; the scenario tests; whether any order test depends on the second path of a bounded turn; how the native daemon picks up a new build.

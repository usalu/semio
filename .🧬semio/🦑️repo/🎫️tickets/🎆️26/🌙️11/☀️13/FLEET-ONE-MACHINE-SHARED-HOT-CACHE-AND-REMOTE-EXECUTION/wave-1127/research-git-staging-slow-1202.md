# 🐢 Why Staging and GitKraken Hang on This Repo (12/02 02:45)

Read-only measurements on g1-server (`git count-objects -vH`, `ls -la .git`, process list); nothing was staged or changed.

## Findings
| Measure | Value | Effect |
|---|---|---|
| Loose objects | **306,928 (3.3 GB)** | every object lookup and every opening client (libgit2 in GitKraken, git) walks 256 fan-out directories full of files |
| Loose objects already in the pack (`prune-packable`) | **251,236** | pure duplicates: nothing ever repacks/prunes the shared object store |
| Pack | 1 pack, 7.1 GB, 2.5 M objects | fine by itself |
| Garbage | 4 half-written temp objects (`tmp_obj_*`) | leftovers of interrupted writes (replica or git) |
| Index | 90 MB, index v4, ~186k entries | every `git add`/`status` reads and rewrites 90 MB |
| `core.fsmonitor=true` | daemon (re)started on demand, then a cold scan of the whole tree | first git command after the daemon is gone waits minutes; the daemon itself costs 0.5–2.5 GB on workers |
| Concurrent git pollers | Claude desktop helper (pid 8149) runs `git status`/`diff` in a loop for its diff view; GitKraken opens the repo | they compete for `.git/index.lock`; a `git add` meanwhile waits or fails with "index.lock exists" |

Stage sharing itself is healthy: `.cache/f/git-index.json` reports `state: shared`; the replica is not refusing the stage.

## Why it got here
Since 11/13 the fleet shares `.git/objects/**` and `refs/**` across 17 machines. Each machine's git writes objects as loose files, the replica copies them everywhere, and no machine owns repacking/pruning — a plain `git gc` on one machine would rewrite the shared store and fight the replica. So loose objects grow without bound with uptime and activity (same pattern as the user rule: everything must stay efficient regardless of uptime).

## Fix (lane H444)
- Fleet-owned object-store maintenance, replica-aware: one designated machine (the archivist/group server) incrementally packs new loose objects into bounded packs and prunes loose duplicates; the replica distributes packs atomically and deletes the pruned loose objects everywhere, on a budget (loose count and size bounds, measured, continuous — no big-bang repacks, no restart). Garbage temp objects of dead writers are swept.
- `core.fsmonitor` off for fleet checkouts (the replica knows every change) — with H440.
- Bounded git polling: a single shared status source instead of N clients each refreshing the 90 MB index (out of our control for third-party apps; ours must not add to it).

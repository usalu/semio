# Fleet Synchronisation of g1-m12 (2026-12-14 19:40)

## Result
This machine (replica `g1-m12`, store `/Volumes/semio-store`) is synchronised with the fleet. No local or remote file was changed in the process.
- **Lag:** 0 events behind every live peer (g1-m07, g1-m14, g1-m20). The group server is 2 events behind, which is normal traffic.
- **Converge record:** `converged`, with no open items.
- **Daemon trust:** `shared-source` verified, nothing lost.
- **The 745 queued incoming changes** are rows the engine counts as stuck (`engine.incoming()` includes unappliable paths). They are the same 745 the daemon has dropped on every apply since this morning, and none is still waiting for an apply that can succeed (`has_open_queue` = false).

## Held events (left held on purpose)
| Origin | Held | Local state | Why it stays held |
|---|---|---|---|
| g1-m20 (live peer, old code: publish level 0 is below the floor of 3) | 240 deletes, mostly ticket `📌️important/📝️.md` files plus 79 test and source files | 161 files are already absent; 79 still exist and equal the base g1-m20 deleted (no local edits) | The daemon applies them once g1-m20 runs newer code. `repo replica confirm --origin=g1-m20` reports nothing to confirm. |
| g1-m13 (this machine's former origin, retired) | 215 puts from 2026-12-12 (mostly `Cargo.lock`) | No local file equals the put; 121 are at the put's base, 94 have changed since | Releasing them would publish stale content over the fleet. Their bytes stay in the store and in `.cache/f/held-stale.jsonl`. |

As a safety copy, the 79 existing files g1-m20 deleted are backed up outside the repo, so the replica does not copy them: `~/Documents/semio-sync-backup-20261214-1935/g1-m20-held-deletes.tar`, with the list of paths alongside.

## The three stale files
`📸️snapshot`, `🔤️base64` and `🕹️interaction` match the store: peers g1-m14, g1-m16 and g1-m18 reasserted their old content on Dec 9–11 (see `repo replica conflicts`). So they are in sync with the fleet. They are also byte-identical to commits from 2026-11-22, 12-06 and 11-08, and HEAD (`934560b5ec91`) has newer versions. Putting HEAD back is a new fleet-wide change, a decision for the user. It is not part of the synchronisation.

## Daemon fix
`ancestorPutVerdictV1` (session "Replica: hold puts of old committed blobs") holds puts of old committed blobs. It is in the shared worktree but not committed. The daemon running here only uses it after the replica binary is rebuilt and restarted.

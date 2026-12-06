# Daemon capacity grant n/a observed (2026-12-04)

## Root cause
The replica supervisor child (`--boot-child run`) takes no grant for itself. The 4096 MB "command ... n/a MB observed" grant is the edit-health TypeScript lane of the replica
(`shared-worktree/replica/edit-health/adapters`, `runEditHealthGrantV1`): it asks `reserveRootCommandCapacityV1` for a retained reservation
(max(typescriptCapacityMegabytes, check kind)) and passed `observe: async () => null`. In `holdHostGrantV1.observeAll` a null observation is never published,
so `observedMegabytes` stays null ("n/a"), the idle rule (`idleClocks`: observed far below reserved) never starts and the grant is charged its static 4096 MB for as long as
the check waits or runs, although the daemon's real RSS (~1.3 GB) is not part of that check and nothing was measured.

## Fix
- `host-capacity/sampling`: new `observeDescendantsMegabytesV1(pid, ...ports)` = footprint of the tree less the footprint of the process alone (never below 0, null when the pid is gone).
- edit-health lane: `observe: pid => observeDescendantsMegabytesV1(pid)`. The grant is now charged what the compilers the check starts hold; waiting/idle checks publish 0 and fall under the existing idle rule (charged 0). The warden behavior is unchanged (no change to warden, retainReservation kept, so nested compiler grants still inherit the retained admission).

## Tests
- `host-capacity/tests/descendants` (JSON fixture + independent Python oracle).
- edit-health tests: the lane observer answers a number for a live pid and null for a gone pid; the retained-admission test no longer asserts a null observation.

## Verification status
Not run: the coordinator forbade `repo` commands (release graph read starved of memory); my queued `repo test-file` was cancelled while waiting at the gate. Pending:
`repo test-file` on `host-capacity/tests/👁️descendants/🟦️.ts` and `edit-health/tests/🟦️.ts`, then `repo typecheck` of both touched modules.

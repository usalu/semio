# Local fleet daemon check

The checkout identifies itself as g1-m07 in machine.json and daemon.lock. The coordinator lists g1-m07 among the old-stage workers. At 14:39 CET, the lock still named PID 62909, which was absent from the process table. The authenticated repo replica status reported the store reachable, synchronization enabled, and the daemon stopped. Fleet status listed no reporting worker for this origin.

Launchd listed tech.semio.fleet.replica with shell PID 48313 and last exit status 1. Its process tree contained only its sleep child at inspection. The supervisor log repeatedly reported `exact managed workspace Source binding required`. The replica status also recorded a failed upgrade attempt triggered by an earlier store-call deadline. The coordinator’s prescribed PID termination cannot target this stale lock. No service state or configuration was changed during this check.

The launch agent executes its installed fleet entry boot.sh. That script selects `~/.local/share/semio/launcher/bin/repo`, which resolves to the older generation `5076492a40c1638d`. The Warden incident earlier reproduced the same Source-binding refusal through this exact old launcher and passed the probe through the verified installed dispatcher at `~/.local/bin/repo`. Restarting the unchanged fleet entry would keep selecting the older executable.

## Foreground recovery

The repository launcher-only installer built and verified a native seed in the ticket-generated directory. Its workspace-bound tool dispatch probe exited 0 and returned the expected challenge. I left the installed LaunchAgent, launcher symlink and consent marker intact. The supported foreground replica command then emitted its startup event on g1-m07 and took the existing daemon lock as PID 33484. Its lock heartbeat moved to 13:44:33 UTC. Fleet reporting had yet to register a ready worker at the first check. The signed GIS Hub retry was still queued for memory.

## Supervised fallback

The foreground native daemon ended with exit 75 after the watchdog found no progress for 1,200 seconds in its follow stage. The isolated launcher then ran the installed boot program’s worktree and sealed-snapshot self-test. It returned boot-self-test-ok 12. I started the normal boot program in a foreground repo session without changing the LaunchAgent. The live worktree failed to load due to the missing reflogEntriesV1 export, and the boot program selected its verified local sealed code `6facc5e315c4`. The latter announced startup against the configured store. Fleet readiness remained unverified at that point.

The sealed fallback applied 5,867 repository updates, progressed through its publish batches and refreshed the origin’s attest.json and head.json in the shared store. The worktree’s attestation module then exported reflogEntriesV1 and the full supervisor import passed through registered Bun. No source edit was needed for that import. Fleet’s ready.json remained older. See [attestation import recheck](replica-attest-import-recheck-2026-12-10.md).

The worker published a fresh readiness receipt at 14:10 UTC. It reports its `repo-mcp` stage waiting on 7,321 outstanding replica events. This establishes current worker reporting with an explicit readiness gate. I left the supervised fallback running while it applies and publishes changes.

## Journal read failure during catch-up

The supervised replica applied another 4,188 updates and logged an error reading g1-m17 segment `000000000041.jsonl` at byte 514,533. A bounded read at a stable writer head of 606,570 bytes and 2,419 declared events found 2,420 complete newline-delimited rows. Exactly one row, row 2,053 at bytes 514,533–514,534, failed JSON parsing. The other rows parsed. The head remained unchanged during the check. The segment belongs to a live writer, and this check did not modify the store. Further fleet availability still depends on the normal replication readiness gate.

The origin’s later attestation reported 74,053 incoming events while its worker readiness check counted 73,142 still to apply. The boot log continued to report completed apply batches and publish events. Fleet worker readiness remains gated on catch-up. [Segment recovery audit](replica-segment-recovery-2026-12-10.md) found no reader-side operation that can repair the active writer’s journal while preserving causality.

### Follow-up after foreground recovery

At 14:57 UTC, the workstation was still affected. The replica lock for origin g1-m07 pointed to PID 83515, which was no longer live. The managed launchd job reported last exit code 1. Its job PID differs from the replica lock PID. The repo launcher used by the managed job previously failed its exact managed workspace Source binding.

The foreground recovery used the verified native launcher and replayed the journal, but remained in catch-up and was stopped gracefully at 14:53 UTC after reaching about 2.6 GiB RSS. This released memory for the local signed GIS Hub build. The managed launchd service was left under its existing supervisor.

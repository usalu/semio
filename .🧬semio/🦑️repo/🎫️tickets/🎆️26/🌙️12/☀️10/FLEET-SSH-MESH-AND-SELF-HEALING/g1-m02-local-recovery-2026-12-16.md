# g1-m02 Local Recovery

The current Mac is fleet origin `g1-m02`. Claude Code required sign-in, so Codex carried out the local recovery using `repo` and the existing fleet ticket.

## Replica and mesh

- Started a receive-only rebaseline and restarted the replica with its retirement guard in force. The comparison completed all 430,804 registered paths. The old healer survived the comparison because the snapshot still contained its old hash even though later server journal entries and the fleet seal contained the expected hash. The standalone `repo replica verify --json` request did not return.
- Restored the healer, mesh program and their two schemas from fleet seal `673232991f0a970c6a5dbf1fb714ef867983c622fae64520375d00bb036bca5c`. Checked each file against the seal and kept the preimages in `.cache/f/lost/1797381800446-000000-g1-m02`. The current healer hash is `f05ff6d2cd1c4d20811bd304bd21d0e1e00f7208fe67d44f7b0a919a462d6dcf`.
- Removed the POSIX mesh launcher’s startup read from the worktree and made it prefer the matching managed Bun executable when the recorded Bun is inside the worktree. Provisioning already repairs the installed gate and its imports. Process samples showed the old startup blocked first opening the worktree helper and then in the dynamic loader opening the worktree runtime. The regenerated launcher started the installed gate and `sshd` on port 22977.
- The roster entry is signed and the mesh admitted 12 peers. Authenticated outbound pings succeeded to `g1-server`, `g1-m08`, and `g1-m13`. The local gate logged successful inbound pings after the launcher restart. The peer records for `g1-server`, `g1-m08`, and `g1-m13` each report a successful authenticated probe back to `g1-m02`.
- Both scenarios in [the launcher regression](mesh-launch-regression.py) failed before their respective fixes and passed afterward using `/bin/sh`. The broader mesh suite passed 36 tests and failed two provisioning assertions. The revocation test admitted no initial peer and the real-sshd test expected one admitted peer but received zero. Both assertions occur before service startup.

The replica LaunchAgent’s boot watchdog reported stalled macOS file access while opening the worktree. Started the installed native daemon directly under its existing lock and retirement guard. The process is writing fresh store attestations and its mesh sidecar is refreshing the signed roster. Automatic restart through the LaunchAgent has yet to be verified.

## Repo installation

The graph-wide install through repo MCP timed out after 300 seconds. A direct script call was refused because it lacked the task invocation envelope. The owner-only Nx attempt reached execution, then rejected line 3 of its local storage journal because the reservation directory was absolute. The Semio backend install completed successfully and activated release generation `971a86d08084` (binary SHA-256 `79dca2c4b2c28b55aedc1c9a7394751fd27adc574c3a4ca1e3b3caaef360bcb0`). This was the prior locally available generation. The newer release from `g1-server` failed the local green-receipt validator and the compatible `g1-m18` receipt’s payload could not be restored. The installed `repo` still rejects `fleet mesh probe`. Authenticated peer verification used the installed mesh client directly.

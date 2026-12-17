# G1 M04 fleet SSH verification

## Confirmed on December 16, 2026

- The Linux host `ueli-workstation-lin-1` is replica origin `g1-m04`.
- The host mesh heartbeat was current at 19:10 UTC. Its SSH gate admitted authenticated calls from `g1-m13`, `g1-m02`, `g1-m12`, and `g1-m15` between 19:09 and 19:10 UTC. Peer reports separately record successful logins to `g1-m04` from `g1-m02`, `g1-m07`, `g1-m08`, `g1-m13`, `g1-m14`, `g1-m15`, `g1-m17`, and `g1-m20`. The local shared `mesh.json` was still dated 06:50 UTC and recorded the earlier user bus failure.
- The mesh user unit is enabled. No lingering marker was visible for `deck`. Inbound SSH worked during the existing user session. Startup before login remains unverified.
- The host replica was running from a store snapshot after worktree code failed to start. A fresh attestation reported publish guard level 3, nine incoming files, and `sync: false`. The server-side stale-base-write retirement was still present. A code fetch had exhausted its retries after a 120-second deadline. Keep the retirement in place until the current code and local convergence are verified.

## Blockers

- The Codex sandbox denied creation of TCP sockets, including connections to the local SSH port and the group server. The fleet scheduler returned HTTP 401. Live outbound, all-pairs, and post-login persistence checks remain open.
- The [g1-m04 prompt](../../☀️10/FLEET-SSH-MESH-AND-SELF-HEALING/local-prompts-2026-12-16.md) lives in the December 10 fleet ticket. The prompt's original listener failure has since cleared during the existing user session.
- The live `repo` implementation failed promotion due to missing `diskInodeAdmissionV1` and `snapshotRemoveEmptyFolderV1` exports. `repo run repo-mcp:install` with live source exited 75 before installation.
- The direct `repo` tool registry did not expose `loginctl`. A retry through the registered Python tool failed before starting because the host-capacity queue was on a read-only filesystem. The `deck` linger marker was still absent after the attempt. No service restart, worktree replacement, or retirement change was made.

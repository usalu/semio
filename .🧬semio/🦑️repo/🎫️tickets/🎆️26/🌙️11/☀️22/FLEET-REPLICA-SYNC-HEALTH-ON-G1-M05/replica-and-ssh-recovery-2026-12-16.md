# G1-M05 Replica and OpenSSH Recovery

## Why the replica stopped

The G1-M05 journal head last advanced on December 14 at 00:59 UTC. The supervisor log recorded startup self-check failures against partially applied worktree code, including missing imports around 23:59 UTC on December 13 and disk-full errors while applying updates starting at 00:21 UTC on December 14. Subsequent daemon launches failed with exit 70 because two newer modules imported `markRebaselineAtV1` from an older local replica entry point that did not export it.

The fallback loader also failed. The Windows view of the NFS share showed the emoji-bearing snapshot filenames decoded as Windows-1252, while the seal listed their original Unicode paths. The loader's exact lookups failed. The last-good copy was older than the fleet's pinned minimum.

## Recovery and verification

I rebuilt the exact pinned snapshot `79cb5a19a9130a60b57dbcfa7da27fd11fdc6220fcc2ed2247384362390a61c0` in the local replica cache. I checked the size and SHA-256 of all 3,789 files against the fleet seal. The files came from 3,245 matching worktree copies, 543 content-addressed store blobs, and one snapshot file read through its NFS filename. The recovery script is `stage-verified-replica-snapshot.mjs`.

The scheduled supervisor picked up the repaired snapshot and started G1-M05 on December 16 at 00:39:30 UTC. At 00:40:21 UTC it reported `running` from the sealed snapshot and the daemon's heartbeat reported `run`.

The daemon then read the coordinator's retirement of G1-M05 for stale-base publishing. The retirement remains active, so the daemon currently neither publishes nor applies fleet changes. The coordinator's gate and the local receive-only rebaseline marker both remain in place. The worktree entry point still needs to catch up once the coordinator re-admits this worker.

## OpenSSH and firewall

I installed the published Win32-OpenSSH 10.4p1 preview ZIP under `%LOCALAPPDATA%\Programs\OpenSSH-Win64` after verifying its published SHA-256. The limited, per-user `semio-fleet-openssh-user` scheduled task starts it at sign-in with the fleet mesh configuration. I verified the TCP 22977 listener and ran the mesh's forced `status` command with a fleet key and the pinned host key after switching the listener to the scheduled task.

The requested firewall change was scoped to the OpenSSH server executable and the local subnet. Windows reported that the UAC operation was canceled, and querying the firewall afterward showed no matching rule. The authenticated SSH test used this workstation's LAN address from the workstation itself. It did not establish inbound reachability from a peer.

[Win32-OpenSSH release and checksum](https://github.com/PowerShell/Win32-OpenSSH/releases/tag/10.4.0.0p1-Preview) · [Microsoft Windows Firewall documentation](https://learn.microsoft.com/en-us/troubleshoot/windows-server/system-management-components/troubleshoot-openssh-windows-firewall-port22)

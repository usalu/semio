# Fleet daemon impact at 16:10 UTC

The checkout is fleet origin `g1-m15`, which the coordinator listed under partial upgrade failed self-check. The lock now reports live PID `71748`, heartbeat enabled, and start `2026-12-10 15:56:09.593 UTC`, or 07:56:09 Pacific. The previous observed daemon PID was `18262`. The process table and lock independently agree on the new start time. I did not issue a restart or change the daemon.

The read-only fleet record shows a current worker heartbeat and a repository MCP stage in progress, with no generation receipt. The worker reader timed out and the backing fleet source returned 401. The new process and heartbeat establish that the earlier daemon has been replaced. A successful bridge snapshot, staged upgrade and self-check remain unverified. The nearby shared file replacements ended at 15:56:07 UTC, but no event attributes those files or the daemon restart to the same writer.

Local lock and process probes `20261210T161043412Z-82931-r1sfga` and `20261210T161054574Z-83200-dvr7nc`. [Initial observation](fleet-daemon-impact-1339.md)

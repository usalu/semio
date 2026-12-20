# Retained Native Stall Log

The fleet store retains `v1/origins/g1-m18/ready-log-native-stalled.txt` for the December 19 native attempt, even though its local run directory was no longer present. The stage began at 05:20:20 UTC, was adopted by a replacement supervisor at 05:42:31, and that supervisor terminated it at 05:53:10 for a reported 600 seconds without output or processor time. The inner repository build watchdog had reported no output while Bun children remained, and the last named phase was reading the build implementation source. Its captured stack excerpts are truncated before identifying the wait. This narrows the stalled operation but does not prove what blocked it or that changing the watchdog timeout would fix it.

A later native failure log records a different sequence: the live tree was not quiet, promotion reported an unstable source, and no compatible green generation was adopted. The separate current failure also includes a signing verification rejection. The replica must finish applying incoming sources before these later conditions can be tested reliably.

`tmutil` reported only macOS update snapshots and no configured Time Machine destination. This does not rule out other backups or content stores for the historical held-back digests.

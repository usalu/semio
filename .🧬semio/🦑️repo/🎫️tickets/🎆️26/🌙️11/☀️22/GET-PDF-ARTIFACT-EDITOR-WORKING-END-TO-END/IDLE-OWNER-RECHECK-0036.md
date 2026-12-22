# Idle owner recheck

Read-only sample at approximately 00:36 UTC on 2026-12-21. The owned playground PID 86862 requested 1024 MiB and was 261 MiB short in the sampled gate evaluation. Capacity reported no idle grants.

The repo-mcp installer retains live nested Cargo PID 33254, whose registry standing reported `cargo:release-compiler`, 405 units and progressing; it is not shown stale or abandoned. Graph-service PID 16432 continued to report zero workspaces, queued/running requests and plans at that instant, with launchd ownership and an advertised 1800-second idle retirement. This observation does not establish a continuous idle interval or authorize stopping it. `repo service host stop --help` describes a draining stop, not an atomic idle-only conditional reclaim. No documented owner command was found that proves and atomically reclaims an idle blocker. No process, queue or policy was changed.

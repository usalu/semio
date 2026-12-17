# MCP Grant Ownership

At 15:52 UTC, read-only process inspection found all four named `repo dev mcp stdio os` owners alive: PIDs 18725, 54159, 90217 and 12281. Each has a live `repo` parent owned by Codex PID 51062. The 18725, 90217 and 12281 owners each have a live `semio-os-mcp` stdio child and a reaper. PID 54159 has its reaper and the host warden child; no immediate MCP binary child appeared in this snapshot. That absence does not establish that its caller has ended or its lifecycle is abandoned.

These are client-owned stdio processes, not the shared graph service. No official idle-client/work status or graceful service drain for these instances was identified in this bounded inspection. Elapsed time and a low instantaneous CPU value are insufficient to establish abandonment. No process was signalled, stopped or otherwise changed; the active Hub remained untouched.

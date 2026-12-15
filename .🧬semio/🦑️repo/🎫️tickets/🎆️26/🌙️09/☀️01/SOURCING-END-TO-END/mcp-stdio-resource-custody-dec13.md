# MCP Stdio Resource Custody

Read-only `ps` and user-owned `lsof` at 17:17 UTC show Bun roots 57214–57217 reparented to PID 1 and running dependency-ensure descendants. Reparenting alone does not establish an orphan: each root's stdout pipe has a live peer held by `repo dev mcp stdio os` wrapper 89759, 92697, 92901, or 50929. Each wrapper is a child of live ChatGPT Codex app-server PID 99628, whose file descriptors 60, 40, 42, and 71 respectively hold its stdin pipe peer. This establishes live descriptor custody, not whether a user is actively issuing requests.

The observed dependency owners include 60225 under 57214, 1096 under 57215, 58704 under 57216, and 60590 under 57217. No supported exact owner teardown or disconnection was established from these observations. Do not infer the four roots are safely stale based on age or PPID. No signal or process mutation was performed.

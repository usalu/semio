# MCP Service Ownership, Dec 15

At the check, `repo capacity status` showed the renderer request PID 84236 waiting for 2,048 MB, 1,070 MB short. Four interactive services were charged to session `codex-2f784dc3`, distinct from session `01a27b13…`. PID 8767 held compiler custody and was progressing through MCP native preparation; PID 22527 had a 2,048 MB pending request, with `mcp-source-identity` listed by the scheduler. PIDs 54159 and 79120 had smaller reservations but no ownership detail identifying a completed agent.

A read-only macOS process ancestry query (PID, PPID, status and process name only) showed each Bun service still has a live `repo` parent and a live common Codex parent 51062: 8767→52348, 54159→54144, 22527→53253, and 79120→60684. The parent chain establishes that they are supervised processes, but it does not prove which agent or client uses each stdio session or whether any session is idle. No exact completed-agent mapping or orphan was established.

`repo scheduler cancel <ticket>` is the supported cancellation for a known owned task; it is not safe to infer a ticket from a PID or cancel an unrelated session. The prior exact MCP task cancellation was separately authorized by the coordinator. No signals, cancellations or priority changes were performed during this audit.

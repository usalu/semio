# MCP Capacity Status

The repository MCP build surface binds capacity_status to repo capacity status --json, with a 98,304-byte stdout limit. The result runner omits structured data over its bound. The JSON status includes estimate history, so a busy history can obscure the live data. The operation catalogue and native status_arguments accept only status and status --json; no existing compact capacity JSON flag or capacity_status file selector is exposed.

The existing repo leases_status structured result has a bounded admission projection from host-capacity/⌨️command/🦀️.rs admission(): floorMegabytes, headroomMegabytes, grants and waiters, alongside the lease wait graph. It does not expose the full host sample. Native repo capacity status in human form provides the host presentation, without the enormous JSON history. A clean future compact MCP view would project the existing bounded observe() snapshot, explicitly retaining host, floor, grants and waits under a closed schema and a strict response size, without triggering preparation or changing capacity decisions. It must not be represented as an existing option.

Captured layout-capacity-1356.json shows the 2048 MB mcp source identity grant PID 39286 with the same PID and process start as the 320 MB root:dev mcp stdio service grant. Native Layout is separately identified by PIDs 35893 and 26362. The label is created in repo library commands/dev runMcpOs during the published OS MCP staging source-probe, via withMcpBuildCapacityV1. Correlation with a repo MCP capacity_status request does not prove that specific call caused this separate OS MCP preparation.

No heavy operation or production edit was made in this investigation.

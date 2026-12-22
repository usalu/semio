# MCP final unit observation

At 23:41–23:42 UTC Cargo PID 17484 and owner PID 64647 remained live. Its semio_os_mcp binary wrapper PID 46647 was sleeping with no direct child and held established connections to the fleet content and execution endpoints. The Cargo log last identified a semio_os_mcp unit-cache miss with changed externs; no offload acceptance or local compiler execution was observed. Fleet aggregate reported zero active offloads, which is not a PID-attributed verdict. The evidence supports a network-capable cache or offload phase but does not establish a remote execution, transfer, lease or specific wait. No process was changed.

Evidence: 20261220T234157462Z-59806-3wjhc3, 20261220T234210973Z-60415-co4t9g and 20261220T234215643Z-60631-4dluyq.

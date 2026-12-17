# Inspector Smoke Findings

On 2026-12-16, `CLIENT_PORT=45671 SERVER_PORT=45672 MCP_AUTO_OPEN_ENABLED=false repo dev mcp inspector os` started after 111 seconds in the machine capacity queue. Inspector 2.19.0 printed an authenticated URL and sandbox URL. GET `/` returned 200, the Inspector HTML, and an injected `window.__INSPECTOR_API_TOKEN__`. Interrupting the command stopped the launch.

The web launcher reported `--server has no effect on the web UI yet; it lists every server in the file`. Version 2 uses one backend and a sandbox, not the version 1 separate proxy. `MCP_SANDBOX_PORT` is the current sandbox setting. Its web client exposes `data-testid="connection-status"` and `data-status="connected"` for browser-driven connection checks. The upstream CLI supports `--cli --config .mcp.json --server semio --method tools/list --format json`; an attempt was cancelled while waiting on the capacity gate, so MCP discovery and actual browser interaction remain unverified by this investigation.

References: https://github.com/modelcontextprotocol/inspector/blob/main/docs/environment-variables.md and https://github.com/modelcontextprotocol/inspector/blob/main/docs/cli-smoke-testing.md.

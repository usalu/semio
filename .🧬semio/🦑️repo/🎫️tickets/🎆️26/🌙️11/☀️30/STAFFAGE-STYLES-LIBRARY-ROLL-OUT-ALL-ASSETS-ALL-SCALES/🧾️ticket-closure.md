# Workspace ticket closure

The workspace `repo mcp` server responds to the MCP handshake, returns `repo://goals` with the `animate` goal, and offers `ticket_close` with a structured `files` array. The desktop's preconnected repo server returned an empty goals resource from outside the workspace.

After the full coverage, schema, volume and visual reviews pass, close this ticket from the workspace. A JSON-RPC call over the repo server's standard input can carry the full path list within the server's 4 MiB line limit. The supported caller sends `initialize`, waits for the response, sends `notifications/initialized`, and then invokes the tool. A read-only handshake verified the path during the rollout.

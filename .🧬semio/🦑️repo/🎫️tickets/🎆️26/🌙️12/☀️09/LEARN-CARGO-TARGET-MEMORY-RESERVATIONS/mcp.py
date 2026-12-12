"""🎫 Send one request to the repository MCP server over stdio."""
import json
import subprocess
import sys

method, params = sys.argv[2], json.load(sys.stdin)
with subprocess.Popen([sys.argv[1], "mcp", "codex"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True) as proc:
    def send(method, params, identifier=None):
        message = dict(jsonrpc="2.0", method=method, params=params)
        if identifier is not None:
            message["id"] = identifier
        proc.stdin.write(json.dumps(message) + "\n")
        proc.stdin.flush()
        if identifier is not None:
            for line in proc.stdout:
                response = json.loads(line)
                if response.get("id") == identifier:
                    return response
            raise RuntimeError("MCP ended before returning a response")

    send("initialize", dict(protocolVersion="2024-11-05", capabilities={}, clientInfo=dict(name="codex", version="1")), 1)
    send("notifications/initialized", {})
    result = send(method, params, 2)
    print(json.dumps(result, ensure_ascii=False))
    proc.stdin.close()
    if "error" in result or result["result"].get("isError"):
        sys.exit(1)

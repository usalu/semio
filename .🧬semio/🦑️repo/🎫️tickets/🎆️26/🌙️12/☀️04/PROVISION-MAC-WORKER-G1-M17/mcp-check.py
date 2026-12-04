import json
from pathlib import Path
import subprocess
import sys

root = Path.cwd()
executable = Path(sys.argv[1]) if len(sys.argv) > 1 else Path.home() / ".local/bin/repo"
requests = [
    {"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
        "protocolVersion": "2024-11-05",
        "capabilities": {},
        "clientInfo": {"name": "worker-readiness-check", "version": "1"},
    }},
    {"jsonrpc": "2.0", "method": "notifications/initialized"},
    {"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}},
    {"jsonrpc": "2.0", "id": 3, "method": "resources/list", "params": {}},
]
payload = "".join(json.dumps(request) + "\n" for request in requests)
proc = subprocess.run(
    [str(executable), "mcp", "codex", "--repo", str(root)],
    input=payload, text=True, capture_output=True, timeout=30, check=False,
)
if proc.returncode:
    sys.exit(proc.stderr.strip() or f"MCP process exited {proc.returncode}")
replies = {reply["id"]: reply for raw in proc.stdout.splitlines()
           if "id" in (reply := json.loads(raw))}
for request_id in (1, 2, 3):
    if request_id not in replies or "error" in replies[request_id]:
        sys.exit(f"MCP request {request_id} failed: {replies.get(request_id)}")
init = replies[1]["result"]
tools = {tool["name"] for tool in replies[2]["result"]["tools"]}
resources = {resource["uri"] for resource in replies[3]["result"]["resources"]}
if init["serverInfo"]["name"] != "repo" or not tools or "repo://goals" not in resources:
    sys.exit("MCP server did not expose the expected repository surface")
print(json.dumps({
    "executable": str(executable), "server": init["serverInfo"],
    "protocolVersion": init["protocolVersion"],
    "tools": len(tools), "resources": len(resources), "goalsResource": True,
}))

"""⏱️ Measures how long the semio MCP gateway takes from launch to its initialize reply, as an MCP client sees it."""
import json, os, subprocess, sys, threading, time
ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), *[".."] * 7))
server = json.load(open(os.path.join(ROOT, ".mcp.json")))["mcpServers"]["semio"]
start = time.time()
proc = subprocess.Popen([server["command"], *server["args"]], cwd=ROOT, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=open(sys.argv[1], "w"), text=True)
proc.stdin.write(json.dumps({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "latency", "version": "0"}}}) + "\n"); proc.stdin.flush()
reply = {}
threading.Thread(target=lambda: reply.update(json.loads(proc.stdout.readline() or "{}")), daemon=True).start()
while not reply and time.time() - start < float(sys.argv[2]) and proc.poll() is None: time.sleep(0.1)
print(json.dumps({"seconds": round(time.time() - start, 2), "ok": "result" in reply, "exited": proc.poll()}))
proc.kill()

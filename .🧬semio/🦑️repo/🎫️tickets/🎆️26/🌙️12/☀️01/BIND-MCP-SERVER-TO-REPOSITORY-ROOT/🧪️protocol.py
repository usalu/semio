import json
import os
from pathlib import Path
import queue
import subprocess
import sys
import threading

binary, root = map(Path, sys.argv[1:3])
mode = sys.argv[3] if len(sys.argv) > 3 else "environment"
explicit = mode == "explicit"
env = os.environ.copy()
for key in ("SEMIO_WORKSPACE_ROOT", "REPO_ROOT"):
    env.pop(key, None)
cwd = root.anchor
if mode != "factory":
    refused = subprocess.run([binary, "mcp"], cwd=cwd, env=env, input="", text=True, capture_output=True, timeout=15)
    assert refused.returncode != 0 and "root not found" in refused.stderr.lower(), refused.stderr
if not explicit:
    env["SEMIO_WORKSPACE_ROOT"] = str(root)
arguments = [binary] if mode == "factory" else ([binary, "mcp", "--repo", str(root)] if explicit else [binary, "mcp"])
process = subprocess.Popen(arguments, cwd=cwd, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, bufsize=1)
messages = queue.Queue()
threading.Thread(target=lambda: [messages.put(line) for line in process.stdout], daemon=True).start()
def request(identifier, method, params):
    process.stdin.write(json.dumps({"jsonrpc": "2.0", "id": identifier, "method": method, "params": params}) + "\n")
    process.stdin.flush()
    while True:
        reply = json.loads(messages.get(timeout=30))
        if reply.get("id") == identifier:
            assert "error" not in reply, reply
            return reply["result"]
try:
    request(1, "initialize", {"protocolVersion": "2025-03-26", "capabilities": {}, "clientInfo": {"name": "root-binding-test", "version": "1"}})
    process.stdin.write(json.dumps({"jsonrpc": "2.0", "method": "notifications/initialized"}) + "\n")
    process.stdin.flush()
    for number, name in enumerate(("goals", "tickets"), 2):
        result = request(number, "resources/read", {"uri": "repo://" + name})
        assert result["contents"][0]["text"].strip(), result
        print(name, "nonempty")
        if name == "tickets":
            cursor = result["contents"][0]["text"].split("Next page: call ticket_page with cursor ")[-1]
            assert len(cursor) > 64
            page = request(4, "tools/call", {"name": "ticket_page", "arguments": {"cursor": cursor}})
            assert json.loads(page["content"][0]["text"])["text"]
            print("ticket_page nonempty")
finally:
    process.terminate()
    try:
        process.wait(timeout=10)
    except subprocess.TimeoutExpired:
        process.kill()
        process.wait(timeout=10)

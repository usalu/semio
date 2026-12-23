"""🛌️ Runs the real `semio` MCP server of a checkout through its idle front and measures it: memory of the process tree before and after the release, the duration of the first call after it, and that a session handle keeps the host.

Usage: python3 -I fleet-native-mcp-idle-real-run.py <checkout root> (the root must hold the staged files; macOS)"""
import json
import os
import queue
import re
import subprocess
import sys
import threading
import time

root = os.path.abspath(sys.argv[1])
quiet = 30
server = json.load(open(os.path.join(root, ".mcp.json"), encoding="utf-8"))["mcpServers"]["semio"]
environment = dict(os.environ, SEMIO_OS_MCP_IDLE_MILLISECONDS=str(quiet * 1000))
process = subprocess.Popen(["bun", os.path.join(root, "📜️script.ts"), *server["args"]], cwd=root, env=environment, stdin=subprocess.PIPE, stdout=subprocess.PIPE)
frames = queue.Queue()
threading.Thread(target=lambda: [frames.put(json.loads(line)) for line in process.stdout if line.startswith(b"{")], daemon=True).start()
notifications, next_id = [], [0]


def request(method, params=None, timeout=1800):
    next_id[0] += 1
    started = time.time()
    send({"id": next_id[0], "method": method, "params": params or {}})
    while True:
        frame = frames.get(timeout=max(1, started + timeout - time.time()))
        if frame.get("id") == next_id[0] and "method" not in frame:
            return frame, time.time() - started
        notifications.append(frame.get("method"))


def send(frame):
    process.stdin.write((json.dumps(dict(frame, jsonrpc="2.0")) + "\n").encode())
    process.stdin.flush()


def tree():
    rows = [line.split(None, 2) for line in subprocess.check_output(["ps", "-axo", "pid=,ppid=,command="], text=True, errors="replace").splitlines()]
    found = [process.pid]
    for pid in found:
        found += [int(row[0]) for row in rows if int(row[1]) == pid]
    sizes = {}
    for pid in found:
        report = subprocess.run(["footprint", "-p", str(pid)], capture_output=True, text=True).stdout
        match = re.search(r"Footprint: (\d+) (KB|MB|GB)", report)
        if match:
            sizes[pid] = int(match[1]) * {"KB": 1 / 1024, "MB": 1, "GB": 1024}[match[2]]
    return len(found), round(sum(sizes.values())), round(sizes.get(process.pid, 0))


def names(frame):
    return sorted(tool["name"] for tool in frame["result"]["tools"])


def show(label, value):
    print(f"{label}: {value}", flush=True)


def check(label, passed):
    show(("PASS " if passed else "FAIL ") + label, "")
    failures.append(label) if not passed else None


failures = []
_, seconds = request("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "idle-real-run", "version": "1"}})
send({"method": "notifications/initialized"})
show("initialize seconds", round(seconds, 1))
call = {"name": "capabilities_search", "arguments": {"query": "create"}}
answer, seconds = request("tools/call", call)
check("first call answers", "result" in answer)
show("first call seconds (includes staging)", round(seconds, 1))
listed = names(request("tools/list")[0])
check("tools/list is not empty", len(listed) > 0)
before = tree()
show("before release: processes, tree MB, front MB", before)
time.sleep(quiet + 30)
after = tree()
show("after release: processes, tree MB, front MB", after)
check("host and native server are gone after the quiet time", after[0] == 1)
answer, seconds = request("tools/list", timeout=10)
check("tools/list answers from memory and is unchanged", names(answer) == listed and tree()[0] == 1)
answer, seconds = request("tools/call", call)
check("first call after release answers", "result" in answer and not answer["result"].get("isError"))
show("first call after release seconds", round(seconds, 1))
answer, _ = request("tools/call", {"name": "context_resolve", "arguments": {}})
check("context_resolve answers", "result" in answer and not answer["result"].get("isError"))
time.sleep(quiet + 30)
check("a resolved session keeps the host", tree()[0] > 1)
process.stdin.close()
try:
    process.wait(timeout=60)
    check("the front ends with its client", True)
except subprocess.TimeoutExpired:
    process.kill()
    check("the front ends with its client", False)
show("notifications seen", sorted(set(filter(None, notifications))))
show("result", "SUCCESS" if not failures else f"FAILED {failures}")
sys.exit(1 if failures else 0)

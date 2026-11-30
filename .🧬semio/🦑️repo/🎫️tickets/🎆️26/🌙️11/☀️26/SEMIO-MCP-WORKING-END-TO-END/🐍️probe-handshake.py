"""🤝️ Records the raw MCP handshake of the semio server: initialize capabilities, every notification, and tools/list before and after readiness.

Usage: python3 🐍️probe-handshake.py [seconds]
"""
import json, os, subprocess, sys, threading, time

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), *[".."] * 7))
ARGS = json.load(open(os.path.join(ROOT, ".mcp.json")))["mcpServers"]["semio"]
T0 = time.time()


def log(kind, obj):
    print(json.dumps({"t": round(time.time() - T0, 2), "kind": kind, "msg": obj})[:3000], flush=True)


def main():
    limit = float(sys.argv[1]) if len(sys.argv) > 1 else 300
    gen = os.path.join(os.path.dirname(__file__), "🗑️generated")
    os.makedirs(gen, exist_ok=True)
    proc = subprocess.Popen([ARGS["command"], *ARGS["args"]], cwd=ROOT, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=open(os.path.join(gen, "" + os.environ.get("HS_TAG", "handshake") + "-stderr.txt"), "w"), text=True, bufsize=1)
    send = lambda o: (proc.stdin.write(json.dumps(o) + "\n"), proc.stdin.flush())
    nid = [100]

    def reader():
        for line in proc.stdout:
            try:
                m = json.loads(line)
            except Exception:
                log("raw", line); continue
            if "method" in m and "id" not in m:
                log("notification", m)
                if m["method"].endswith("list_changed"):
                    nid[0] += 1
                    send({"jsonrpc": "2.0", "id": nid[0], "method": m["method"].split("/")[1] + "/list", "params": {}})
            elif "method" in m:
                log("server-request", m)
                send({"jsonrpc": "2.0", "id": m["id"], "result": {}})
            else:
                r = m.get("result", {})
                if isinstance(r, dict) and "tools" in r:
                    log("tools", {"id": m["id"], "count": len(r["tools"]), "names": [t["name"] for t in r["tools"]]})
                else:
                    log("response", m)

    threading.Thread(target=reader, daemon=True).start()
    send({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {"roots": {"listChanged": True}}, "clientInfo": {"name": "claude-code", "version": "2"}}})
    time.sleep(1)
    send({"jsonrpc": "2.0", "method": "notifications/initialized"})
    send({"jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {}})
    while time.time() - T0 < limit and proc.poll() is None:
        time.sleep(1)
    send({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}})
    time.sleep(5)
    proc.terminate()


if __name__ == "__main__":
    main()

"""⏱️ Times the JSON-RPC initialize reply of the semio MCP stdio server started exactly as .mcp.json does.

Usage: python3 🐍️time-initialize.py [tag] [limit-seconds] [linger-seconds-after-reply]
"""
import json, os, subprocess, sys, threading, time

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), *[".."] * 7))
SPEC = json.load(open(os.path.join(ROOT, ".mcp.json")))["mcpServers"]["semio"]
TAG = sys.argv[1] if len(sys.argv) > 1 else "run"
LIMIT = float(sys.argv[2]) if len(sys.argv) > 2 else 65
LINGER = float(sys.argv[3]) if len(sys.argv) > 3 else 0


def main():
    gen = os.path.join(os.path.dirname(os.path.abspath(__file__)), "🗑️generated")
    os.makedirs(gen, exist_ok=True)
    started = time.time()
    proc = subprocess.Popen([SPEC["command"], *SPEC["args"]], cwd=ROOT, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=open(os.path.join(gen, f"time-initialize-{TAG}-stderr.txt"), "w"), text=True, bufsize=1)
    reply = {}

    def reader():
        for line in proc.stdout:
            try:
                message = json.loads(line)
            except ValueError:
                continue
            if message.get("id") == 1 and "initialize" not in reply:
                reply["initialize"] = time.time() - started

    threading.Thread(target=reader, daemon=True).start()
    request = {"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "probe", "version": "1"}}}
    proc.stdin.write(json.dumps(request) + "\n")
    proc.stdin.flush()
    while time.time() - started < LIMIT and "initialize" not in reply and proc.poll() is None:
        time.sleep(0.05)
    if "initialize" in reply:
        time.sleep(LINGER)
    result = {"tag": TAG, "initializeSeconds": round(reply["initialize"], 2) if "initialize" in reply else None, "limitSeconds": LIMIT}
    proc.terminate()
    try:
        proc.wait(5)
    except subprocess.TimeoutExpired:
        proc.kill()
    print(json.dumps(result))
    with open(os.path.join(gen, f"time-initialize-{TAG}.json"), "w") as out:
        json.dump(result, out)


if __name__ == "__main__":
    main()

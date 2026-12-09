"""🔭️ Lists the semio OS MCP surface (tools, resources, resource templates, prompts) over stdio and dumps it to 🗑️generated/surface.json.

Usage: python3 🐍️list-surface.py [max_wait_seconds]

Starts the `semio` entry of the repo `.mcp.json` from the repo root, polls `tools/list` every 10 s until it is non-empty (catalog warming), then pages through the other lists by `nextCursor`. See https://modelcontextprotocol.io/specification/2025-06-18/server/tools
"""
import json, os, re, subprocess, sys, threading, time, queue

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, *[".."] * 7))
ARGS = json.load(open(os.path.join(ROOT, ".mcp.json")))["mcpServers"]["semio"]
OUT = os.path.join(HERE, "🗑️generated")
SURFACE = os.path.join(OUT, "surface.json")
STDERR = os.path.join(OUT, "surface-stderr.txt")
RETRY_INTERVAL, REQUEST_TIMEOUT, INIT_TIMEOUT = 10, 60, 300


def short(text, limit=240):
    flat = re.sub(r"\s+", " ", text or "").strip()
    return flat if len(flat) <= limit else flat[: limit - 1] + "…"


class Client:
    def __init__(self, proc):
        self.proc, self.q, self.next_id, self.dead, self.notifications = proc, queue.Queue(), 1, False, []
        threading.Thread(target=self._read, daemon=True).start()

    def _read(self):
        for line in self.proc.stdout:
            try:
                msg = json.loads(line)
            except ValueError:
                continue
            if "method" in msg and "id" in msg:
                self._reply_server_request(msg)
            elif "method" in msg:
                self.notifications.append(msg["method"])
            else:
                self.q.put(msg)
        self.dead = True
        self.q.put(None)

    def _send(self, obj):
        self.proc.stdin.write(json.dumps(obj) + "\n")
        self.proc.stdin.flush()

    def _reply_server_request(self, msg):
        if msg["method"] == "ping":
            self._send({"jsonrpc": "2.0", "id": msg["id"], "result": {}})
        else:
            self._send({"jsonrpc": "2.0", "id": msg["id"], "error": {"code": -32601, "message": "method not found"}})

    def notify(self, method, params=None):
        self._send({"jsonrpc": "2.0", "method": method, **({"params": params} if params is not None else {})})

    def request(self, method, params=None, timeout=REQUEST_TIMEOUT):
        if self.dead:
            return {"error": {"message": "server exited"}}
        rid = self.next_id
        self.next_id += 1
        self._send({"jsonrpc": "2.0", "id": rid, "method": method, "params": params or {}})
        deadline = time.time() + timeout
        while time.time() < deadline:
            try:
                msg = self.q.get(timeout=min(1, max(0.1, deadline - time.time())))
            except queue.Empty:
                continue
            if msg is None:
                return {"error": {"message": "server exited"}}
            if msg.get("id") == rid:
                return msg
        return {"error": {"message": f"timeout after {timeout}s"}}


def list_all(client, method, key):
    items, cursor, pages = [], None, 0
    while True:
        reply = client.request(method, {} if cursor is None else {"cursor": cursor})
        if "error" in reply:
            return items, reply["error"]
        result = reply.get("result", {})
        items += result.get(key, [])
        cursor = result.get("nextCursor")
        pages += 1
        if not cursor or pages > 1000:
            return items, None


def stderr_tail(limit=4000):
    try:
        return open(STDERR, encoding="utf-8", errors="replace").read()[-limit:]
    except OSError:
        return ""


def main():
    max_wait = float(sys.argv[1]) if len(sys.argv) > 1 else 900
    os.makedirs(OUT, exist_ok=True)
    started = time.time()
    proc = subprocess.Popen(
        [ARGS["command"], *ARGS["args"]], cwd=ROOT, env=dict(os.environ),
        stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=open(STDERR, "w"), text=True, bufsize=1,
    )
    client = Client(proc)
    surface = {"command": [ARGS["command"], *ARGS["args"]], "cwd": ROOT}
    init = client.request("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "surface-probe", "version": "0"}}, timeout=INIT_TIMEOUT)
    surface["initialize"] = init.get("result") or init
    if "error" in init:
        surface["error"] = {"stage": "initialize", "detail": init["error"]}
    else:
        client.notify("notifications/initialized")
        attempts, tools = 0, []
        while not client.dead and time.time() - started < max_wait:
            attempts += 1
            tools, tools_error = list_all(client, "tools/list", "tools")
            surface.setdefault("toolsListErrors", []).append(tools_error) if tools_error else None
            if tools:
                break
            time.sleep(RETRY_INTERVAL)
        surface["toolsListAttempts"] = attempts
        surface["waitedSeconds"] = round(time.time() - started, 1)
        if not tools:
            surface["error"] = {"stage": "tools/list", "detail": "empty after retries" if not client.dead else "server exited"}
        resources, resource_error = list_all(client, "resources/list", "resources")
        templates, template_error = list_all(client, "resources/templates/list", "resourceTemplates")
        prompts, prompt_error = list_all(client, "prompts/list", "prompts")
        surface.update({
            "tools": [{"name": t["name"], "title": t.get("title"), "description": short(t.get("description")), "inputSchema": t.get("inputSchema", {}), "annotations": t.get("annotations")} for t in tools],
            "resources": [{"uri": r["uri"], "name": r.get("name"), "description": short(r.get("description")), "mimeType": r.get("mimeType")} for r in resources],
            "resourceTemplates": [{"uriTemplate": r["uriTemplate"], "name": r.get("name"), "description": short(r.get("description")), "mimeType": r.get("mimeType")} for r in templates],
            "prompts": [{"name": p["name"], "description": short(p.get("description")), "arguments": p.get("arguments", [])} for p in prompts],
            "listErrors": {k: v for k, v in {"resources": resource_error, "resourceTemplates": template_error, "prompts": prompt_error}.items() if v},
            "notifications": sorted(set(client.notifications)),
        })
    if proc.poll() is None:
        proc.terminate()
        try:
            proc.wait(timeout=10)
        except subprocess.TimeoutExpired:
            proc.kill()
    surface["exitCode"] = proc.returncode
    if surface.get("error") or not surface.get("tools"):
        surface["stderrTail"] = stderr_tail()
    with open(SURFACE, "w", encoding="utf-8") as handle:
        json.dump(surface, handle, ensure_ascii=False, indent=2)
    summary = {k: len(surface.get(k, [])) for k in ("tools", "resources", "resourceTemplates", "prompts")}
    print(json.dumps({"summary": summary, "serverInfo": (surface["initialize"] or {}).get("serverInfo"), "error": surface.get("error"), "waitedSeconds": surface.get("waitedSeconds")}, ensure_ascii=False))
    sys.exit(1 if surface.get("error") else 0)


if __name__ == "__main__":
    main()

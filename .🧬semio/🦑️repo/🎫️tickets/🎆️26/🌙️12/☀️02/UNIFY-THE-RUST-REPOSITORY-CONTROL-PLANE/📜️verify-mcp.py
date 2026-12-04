"""🔌️ Compares complete MCP contracts by following every cursor."""
from pathlib import Path
import json
import os
import selectors
import subprocess

ticket = Path(__file__).parent / "🗑️generated"
programs = {
    "installed": Path.home() / ".local/bin/repo",
    "native": ticket / "entry-standalone/repo",
    "prior": ticket / "entry-backup/repo",
    "candidate": ticket / "entry-final/repo",
    "backend": ticket / "entry-final/repo-build",
}

def query(program, profile):
    child = subprocess.Popen(
        [program, "mcp"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        env={**os.environ, "SEMIO_LANGUAGE": "en", "SEMIO_REPO_MCP_CLIENT": profile},
    )
    next_id = 0
    with selectors.DefaultSelector() as selector:
        selector.register(child.stdout, selectors.EVENT_READ)

        def request(method, params=None, notification=False):
            nonlocal next_id
            message = {"jsonrpc": "2.0", "method": method}
            if params is not None:
                message["params"] = params
            if not notification:
                next_id += 1
                message["id"] = next_id
            child.stdin.write((json.dumps(message) + "\n").encode())
            child.stdin.flush()
            if notification:
                return None
            assert selector.select(10), (program, profile, method)
            reply = json.loads(child.stdout.readline())
            assert reply.get("id") == next_id, reply
            return reply

        def collect(method, field):
            rows, cursor, seen = [], None, set()
            while True:
                answer = request(method, {"cursor": cursor} if cursor else {})
                if "error" in answer:
                    return {"error": answer["error"]}
                rows.extend(answer["result"][field])
                cursor = answer["result"].get("nextCursor")
                if not cursor:
                    return rows
                assert cursor not in seen, method
                seen.add(cursor)

        try:
            init = request("initialize", {
                "protocolVersion": "2025-03-26", "capabilities": {},
                "clientInfo": {"name": "schema-parity", "version": "1"},
            })
            request("notifications/initialized", notification=True)
            data = {"initialize": init["result"]}
            groups = [
                ("tools/list", "tools"), ("resources/list", "resources"),
                ("resources/templates/list", "resourceTemplates"),
                ("prompts/list", "prompts"), ("tasks/list", "tasks"),
            ]
            for method, field in groups:
                data[field] = collect(method, field)
            return data
        finally:
            child.stdin.close()
            try:
                child.wait(timeout=3)
            except subprocess.TimeoutExpired:
                child.kill()
                child.wait()

if __name__ == "__main__":
    for profile in ("generic", "cursor", "copilot", "claude", "codex", "kiro"):
        results = {name: query(program, profile) for name, program in programs.items()}
        (ticket / ("mcp-" + profile + ".json")).write_text(json.dumps(results, ensure_ascii=False, indent=2))
        print(profile, {key: len(value["tools"]) for key, value in results.items()})
        for key, identifier in (("tools", "name"), ("resources", "uri"), ("prompts", "name")):
            a = {row[identifier]: row for row in results["backend"][key]}
            b = {row[identifier]: row for row in results["candidate"][key]}
            diffs = {k: [label for label in sorted(set(a[k]) | set(b[k])) if a[k].get(label) != b[k].get(label)] for k in sorted(set(a) & set(b))}
            print(key, "missing", sorted(set(a) - set(b)), "extra", sorted(set(b) - set(a)),
                  "differences", {k: v for k, v in diffs.items() if v} if profile == "generic" else sum(bool(v) for v in diffs.values()))

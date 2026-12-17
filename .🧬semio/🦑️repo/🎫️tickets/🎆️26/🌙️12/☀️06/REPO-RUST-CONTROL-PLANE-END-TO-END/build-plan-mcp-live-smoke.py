"""Call the installed MCP plan tool for a real current-graph target without launching it."""

from hashlib import sha256
import json
import os
from pathlib import Path
from queue import Empty, Queue
import subprocess
import sys
import tempfile
from threading import Thread
from time import monotonic


TARGET = "@leutwiler/realparts-of-powers-z-n:build:release"
CLEAN = (
    "SEMIO_REPO_SEAL", "SEMIO_RUNTIME", "SEMIO_RUN_DIRECTORY", "SEMIO_RUN_ID",
    "SEMIO_BUILD_MODE", "SEMIO_BUILD_PARALLEL", "SEMIO_OFFLOAD", "SEMIO_BUILD_REUSE_GRAPH",
    "SEMIO_BUILD_GRAPH_PATH", "SEMIO_BUILD_GRAPH_DIGEST", "SEMIO_BUILD_TASK_PLAN_REPLY", "SEMIO_BUILD_PLAN_REPLY",
)


def heads():
    observed = {}
    for branch in ("m", "native"):
        path = Path(".cache/b/g") / branch / "generations/current.json"
        facts = path.stat()
        observed[branch] = (facts.st_dev, facts.st_ino, facts.st_mtime_ns, sha256(path.read_bytes()).hexdigest())
    return observed


def stream(pipe, rows):
    for line in pipe:
        rows.put(line)
    rows.put(None)


def exchange(binary, diagnostics):
    env = {key: value for key, value in os.environ.items() if key not in CLEAN}
    env.update(SEMIO_LANGUAGE="en", SEMIO_BUILD_GRAPH_POLICY="current", SEMIO_REPO_PROFILE="1")
    rows = Queue()
    command = [binary, f"--repo={Path.cwd()}", "mcp", "--language=en"]
    with subprocess.Popen(command, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          stderr=diagnostics, text=True, encoding="utf-8") as child:
        reader = Thread(target=stream, args=(child.stdout, rows), daemon=True)
        reader.start()
        def send(method, params, label=None):
            message = {"jsonrpc": "2.0", "method": method, "params": params}
            if label is not None:
                message["id"] = label
            child.stdin.write(json.dumps(message) + "\n")
            child.stdin.flush()

        def receive(label, seconds):
            deadline = monotonic() + seconds
            while monotonic() < deadline:
                try:
                    line = rows.get(timeout=max(0.01, deadline - monotonic()))
                except Empty:
                    break
                if line is None:
                    raise RuntimeError(f"MCP closed before reply {label}")
                reply = json.loads(line)
                if reply.get("id") == label:
                    return reply
            raise TimeoutError(f"MCP request {label} exceeded {seconds} seconds")

        try:
            send("initialize", {"protocolVersion": "2025-11-25", "capabilities": {},
                                "clientInfo": {"name": "current-plan-smoke", "version": "1"}}, 1)
            assert "result" in receive(1, 5)
            send("notifications/initialized", {})
            send("tools/call", {"name": "plan_task", "arguments": {
                "target": TARGET, "tool": "semio", "workers": "off", "language": "en", "exclude_dependencies": True,
            }}, 2)
            return receive(2, 55)
        finally:
            child.stdin.close()
            try:
                child.wait(timeout=5)
            except subprocess.TimeoutExpired:
                child.terminate()
                try:
                    child.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    child.kill()
                    child.wait()


def main():
    before = heads()
    try:
        with tempfile.TemporaryFile(dir=Path(__file__).parent / "🗑️generated", mode="w+") as log:
            try:
                reply = exchange(Path(sys.argv[1]).resolve(strict=True), log)
            except (TimeoutError, RuntimeError):
                log.seek(0)
                print(log.read()[-2500:], file=sys.stderr)
                raise
        assert "result" in reply and not reply["result"].get("isError"), reply
        envelope = reply["result"]["structuredContent"]
        assert envelope["ok"] and envelope["exitCode"] == 0, envelope
        assert "--dry-run" in envelope["command"], envelope
        plan = envelope["data"]["tasks"]
        assert plan["roots"] == [TARGET] and set(plan["tasks"]) == {TARGET}, plan
        assert not plan["dependencies"][TARGET], plan
        print(json.dumps({"target": TARGET, "dryRun": True, "plannedTasks": len(plan["tasks"])}))
    finally:
        assert heads() == before, "A public graph head changed during the smoke"


if __name__ == "__main__":
    main()

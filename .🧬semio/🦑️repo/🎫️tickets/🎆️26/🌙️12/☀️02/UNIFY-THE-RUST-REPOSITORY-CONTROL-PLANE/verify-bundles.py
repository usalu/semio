"""🧪️ Verify real stdio bundle inventory and refresh in a single MCP session."""
from contextlib import contextmanager
import json
import os
from pathlib import Path
from queue import Queue
import shutil
import subprocess
import sys
import tempfile
from threading import Thread

ticket = Path(__file__).resolve().parent
root = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
generated = ticket / "🗑️generated"
program = Path(sys.argv[1]).resolve()
node = shutil.which("node")
assert node, "Registered Node executable required"
module = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🗂️codebase"
fixture = json.loads((module / "🧪️tests/🧫️fixtures/grouped-bundles.json").read_text())


@contextmanager
def inventory(workspace):
    child = subprocess.Popen([program, "mcp", "--repo", workspace], cwd=root,
                             env=dict(os.environ, SEMIO_LANGUAGE="en", SEMIO_REPO_MCP_CLIENT="codex"),
                             stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, encoding="utf-8")
    messages = Queue()
    def collect():
        for line in child.stdout:
            messages.put(line)
    thread = Thread(target=collect, daemon=True)
    thread.start()
    last_id = 0

    def request(method, params=None, notify=False):
        nonlocal last_id
        message = {"jsonrpc": "2.0", "method": method}
        if params:
            message["params"] = params
        if not notify:
            last_id += 1
            message["id"] = last_id
        child.stdin.write(json.dumps(message) + "\n")
        child.stdin.flush()
        if not notify:
            received = json.loads(messages.get(timeout=30))
            assert received.get("id") == last_id and "error" not in received, received
            return received["result"]

    def read():
        contents = request("resources/read", {"uri": "repo://bundles"})["contents"]
        assert len(contents) == 1 and contents[0]["uri"] == "repo://bundles"
        oracle = subprocess.run([node, "-e", "process.stdout.write(JSON.stringify(require('yaml').parse(require('node:fs').readFileSync(0,'utf8'))));"],
                                cwd=root, input=contents[0]["text"], text=True, capture_output=True, check=True, timeout=10)
        return json.loads(oracle.stdout)["repo"]["bundles"]

    try:
        request("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "bundle-proof", "version": "1"}})
        request("notifications/initialized", notify=True)
        yield read
    finally:
        child.stdin.close()
        try:
            assert child.wait(timeout=10) == 0, child.stderr.read()
        finally:
            if child.poll() is None:
                child.kill()
                child.wait()


with inventory(root) as read:
    rows = read()
    expected = {"repo/cli": "⌨️cli", "repo/mcp": "🔌️mcp", "repo/codebase": "🗂️codebase"}
    for name, directory in expected.items():
        actual = next(row for row in rows if row["name"] == name)
        assert actual["root"] == f"🧰️framework/🛍️products/🦑️repo/🔨️modules/{directory}", actual
        assert actual["id"].replace("\ufe0f", "").startswith("🧰repo"), actual
    assert all("/📦️packages/" not in row["root"] for row in rows), rows
    print(f"Live MCP inventory lists {len(rows)} bundles and binds the repo CLI, MCP and codebase to their declared technology")

with tempfile.TemporaryDirectory(prefix="gb-", dir=generated) as scratch:
    workspace = Path(scratch)
    for row in fixture["entries"]:
        file = workspace / row["path"]
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(row["content"], encoding="utf-8")
    with inventory(workspace) as read:
        rows = read()
        assert [row["name"] for row in rows] == [row["name"] for row in fixture["bundles"]], rows
        marker = workspace / "frame/🛍️products/🦑️repo/README.md"
        updated = marker.with_suffix(".tmp")
        updated.write_text(marker.read_text(encoding="utf-8").replace("name: repo", "name: live"), encoding="utf-8")
        updated.replace(marker)
        rows = read()
        assert [row["name"] for row in rows] == ["live/cli", "live/mcp", "nested/interface"], rows
        print("The same MCP session observes an atomic technology declaration change on its next resource read")

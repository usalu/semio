"""🧭 Compare scoped Rust observations and durable source edits with independent fixtures."""
import json
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile

binary, fixtures, scratch = map(Path, sys.argv[1:])
with tempfile.TemporaryDirectory(prefix="scope-", dir=scratch) as temporary:
    root = Path(temporary)
    def run(*args):
        process = subprocess.run([binary, "--repo", root, *args, "--json"], capture_output=True, text=True, timeout=30)
        assert process.returncode == 0, (args, process.stderr)
        return process.stdout
    cache = root / ".🧬semio/🦑️repo/⚡️cache/breaches"
    cache.mkdir(parents=True)
    scopes = ["src/lib.rs", "src/lib.rs#Header", "src/lib.rs::f", "src/other.rs", "src/lib.rsx"]
    db = sqlite3.connect(":memory:")
    db.execute("CREATE TABLE observations (id INTEGER, scope TEXT)")
    for i, scope in enumerate(scopes):
        db.execute("INSERT INTO observations VALUES (?, ?)", (i, scope))
        record = {"id": str(i), "summary": scope, "kind": "code/section/empty", "scope": scope}
        (cache / (str(i) + ".json")).write_text(json.dumps({"entityId": scope, "script": "probe", "breachs": [record]}))
    expected = [str(n) for n, in db.execute("SELECT scope FROM observations WHERE scope=? OR scope LIKE ? OR scope LIKE ? ORDER BY id", ("src/lib.rs", "src/lib.rs#%", "src/lib.rs::%"))]
    observed = json.loads(run("analyze", "src/lib.rs"))
    assert [row["scope"] for row in observed["analyze"]["breachs"]] == expected, observed
    source = root / "source.tsx"
    source.write_bytes(next((fixtures / "🧪️file-fixable").glob("*.tsx")).read_bytes())
    wanted = next((fixtures / "🧪️file-fixable-expected").glob("*.tsx")).read_bytes()
    before = source.read_bytes()
    run("autofix", source.name)
    assert source.read_bytes() == wanted and wanted != before
    assert (root / ".workspace-events").is_dir()
    run("autofix", source.name)
    assert source.read_bytes() == wanted
    print("Three matched observations; fixture repair was retained and idempotent.")

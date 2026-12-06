"""📦 Compare real Rust package-root allocation with SQLite's ordered path oracle."""
from pathlib import Path
import hashlib
import json
import os
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
domain = Path("🧰️framework/🔨️modules/🏃️process/🧰️tools").resolve()
source = domain / "🔎️resolve/package-roots.rs"
fixture = json.loads((domain / "🧪️tests/🔎️resolve/package-roots.json").read_text())["earlyMatch"]
label = sys.argv[1]
with tempfile.TemporaryDirectory(dir=generated, prefix="roots-") as scratch:
    base = Path(scratch)
    with sqlite3.connect(":memory:") as catalog:
        catalog.execute("CREATE TABLE installs(name TEXT)")
        for i in reversed(range(fixture["installations"])):
            name = str(i).zfill(fixture["nameWidth"])
            (base / "store" / name).mkdir(parents=True)
            catalog.execute("INSERT INTO installs VALUES (?)", (name,))
        expected = [fixture["pattern"].replace("*", name) for name, in catalog.execute("SELECT name FROM installs ORDER BY CAST(name AS BLOB)")]
    assert [expected[0], expected[-1]] == [fixture["expectedFirst"], fixture["expectedLast"]]
    probe = base / "measure"
    subprocess.run(["repo", "--lang=en", "tools", "exec", "--light", "rustc", "--", "--edition=2024", "-O", ticket / "measure-wildcard-roots.rs", "-o", probe], env=dict(os.environ, ROOTS_SOURCE=str(source)), check=True)
    rows = {}
    for count in (1, len(expected)):
        output = subprocess.check_output([probe, base, fixture["pattern"], str(count)], text=True)
        size, path = output.rstrip().split(" ", 1)
        assert Path(path).as_posix() == expected[count - 1]
        rows[str(count)] = int(size)
    result = dict(bytes=rows, sourceSha256=hashlib.sha256(source.read_bytes()).hexdigest(), installations=len(expected))
    (generated / "routes" / ("wildcard-root-allocations-" + label + ".json")).write_text(json.dumps(result, indent=2))
    print(result)
    assert rows["1"] < rows[str(len(expected))] // 2, "first match pays for the full installation path collection"

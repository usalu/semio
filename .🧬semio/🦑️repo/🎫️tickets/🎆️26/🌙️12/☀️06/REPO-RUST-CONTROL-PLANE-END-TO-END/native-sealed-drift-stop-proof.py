"""Exercise the actual sealed drift batch observer using authenticated retained artifacts."""

from hashlib import file_digest
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile

compiler, sdk, capsule, module, active = (Path(arg).resolve(strict=True) for arg in sys.argv[1:])
generated = Path(__file__).parent / "🗑️generated"
files = capsule / "files"
roster = json.loads((capsule / "evidence.json").read_bytes())["files"]
links = []
for name in ("serde", "serde_json"):
    archive, = files.glob(f"lib{name}-*.rlib")
    for path in (archive, archive.with_suffix(".rmeta")):
        with path.open("rb") as stream:
            assert not path.is_symlink() and file_digest(stream, "sha256").hexdigest() == roster[path.name]
        links.append(f"--extern={name}={path}")

with tempfile.TemporaryDirectory(prefix="native-drift-stop-", dir=generated) as scratch:
    source = Path(scratch) / "proof.rs"
    source.write_text(
        "#[path = " + json.dumps(str(module), ensure_ascii=False) + "] mod stream;\n"
        + "#[path = " + json.dumps(str(active), ensure_ascii=False) + "] mod active;\n",
        encoding="utf-8",
    )
    output = Path(scratch) / "proof"
    environment = dict(os.environ, SDKROOT=str(sdk), TMPDIR=scratch, TMP=scratch, TEMP=scratch)
    target_lib = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
    subprocess.run(
        [compiler, "--edition=2021", "--test", source, "-o", output, f"-Ldependency={files}", *links,
         "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={target_lib.parent / 'bin/rust-lld'}"],
        check=True, env=environment,
    )
    subprocess.run([output], check=True, env=environment)

cases = json.loads((module.parent / "🧪️tests/🔣️.json").read_bytes())
db = sqlite3.connect(":memory:")
for row in cases:
    rows, stopped = db.execute(
        "SELECT CASE WHEN ? THEN json_array() WHEN ? = 'complete' THEN json_array(0, 1) "
        "ELSE json_array(0) END, ? <> 'complete'",
        (row["before"], row["trigger"], row["trigger"]),
    ).fetchone()
    assert json.loads(rows) == row["rows"] and bool(stopped) == row["stopped"], row["name"]
print(f"SQLite agreed on {len(cases)} stream fixtures")
occupancy = json.loads((active.parent / "🔣️.json").read_bytes())
for row in occupancy:
    can_start, = db.execute("SELECT COUNT(*) = 0 FROM json_each(?)", (json.dumps([True] * row["retained"]),)).fetchone()
    assert bool(can_start) == row["canStart"], row["phase"]
print(f"SQLite agreed on {len(occupancy)} physical walk occupancy fixtures")

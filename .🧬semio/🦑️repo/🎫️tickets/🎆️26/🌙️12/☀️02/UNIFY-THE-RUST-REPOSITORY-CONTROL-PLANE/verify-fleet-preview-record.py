"""Check portable preview cases using physical file types and the SQLite JSON reader."""
from pathlib import Path
import json
import sqlite3
import tempfile
import stat

ticket = Path(__file__).parent
fixture = next(Path("🧰️framework").rglob("preview-record.json"))
data = json.loads(fixture.read_bytes())
database = sqlite3.connect(":memory:")
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as directory:
    area = Path(directory)
    source = area/"report.json"
    source.write_text(json.dumps(data["record"]))
    path = area/"ready.json"
    for step in data["steps"]:
        if step["kind"] == "regular":
            path.write_bytes(source.read_bytes())
        elif step["kind"] == "directory":
            path.mkdir()
        else:
            path.symlink_to(source)
        ready = stat.S_ISREG(path.lstat().st_mode) and database.execute(
            "select json_type(?, '$.state')='text' and json_type(?, '$.ready') in ('true','false')",
            [path.read_bytes()]*2).fetchone()[0] == 1
        assert ready == step["preview"], step
        if path.is_dir():
            path.rmdir()
        else:
            path.unlink()
        print(step["kind"], ready)

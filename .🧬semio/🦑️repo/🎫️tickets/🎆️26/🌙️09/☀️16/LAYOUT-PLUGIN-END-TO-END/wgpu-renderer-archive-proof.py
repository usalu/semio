"""🧪 Checks the fresh renderer browser gate with an independent SQLite projection."""
from importlib.util import module_from_spec, spec_from_file_location
import json
from pathlib import Path
import sqlite3

ticket = Path(__file__).parent
spec = spec_from_file_location("renderer_archive_gate", ticket / "wgpu-renderer-archive-gate.py")
gate = module_from_spec(spec)
spec.loader.exec_module(gate)
fixture = json.loads((ticket / "wgpu-renderer-archive-proof.json").read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as database:
    for case in fixture["cases"]:
        start, finish = case["run"]
        created = case["created"]
        query = """
            SELECT count(*) = 3 AND sum(value BETWEEN ? AND ?) = 3 AND ? <> ?
            FROM json_each(?)
        """
        sql = database.execute(query, (start, finish, case["previous"], case["current"], json.dumps(created))).fetchone()[0]
        assert bool(sql) == case["expected"], case["name"]
        assert gate.fresh_renderer(start, finish, created, case["previous"], case["current"]) == case["expected"], case["name"]
print(f"{len(fixture['cases'])} renderer cases matched SQLite")

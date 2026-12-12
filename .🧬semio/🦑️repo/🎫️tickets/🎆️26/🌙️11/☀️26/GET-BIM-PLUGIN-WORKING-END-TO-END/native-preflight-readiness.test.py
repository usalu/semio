"""🧪️ Verify readiness contention against managed exit receipt fixtures."""
import json
from pathlib import Path
import runpy
import sqlite3
from contextlib import closing
import tempfile
import unittest

TICKET = Path(__file__).parent
PREFLIGHT = runpy.run_path(str(TICKET / "native-house-preflight.py"))

class NativeReadinessTest(unittest.TestCase):
    def test_only_a_proven_terminal_attempt_clears_the_readiness_marker(self):
        rows = json.loads((TICKET / "native-preflight-readiness.vectors.json").read_text())["cases"]
        with closing(sqlite3.connect(":memory:")) as oracle:
            for row in rows:
                with self.subTest(case=row["id"]), tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated") as directory:
                    root = Path(directory)
                    ready = root / "ready"
                    ready.mkdir()
                    marker = ready / "running.json"
                    started = 100
                    end = {"early": 99, "future": 300, "terminal": 130}.get(row["exit"])
                    file = ready / f"repo-mcp-{99 if row['record'] == 'wrong-name' else started}-88.exit"
                    if row["record"] == "outside":
                        file = root / file.name
                    if row["record"] != "absent":
                        marker.write_text(json.dumps({"stage":"repo-mcp","pid":88,"startedMs":started,"exitFile":str(file)}))
                    if row["exit"] == "invalid":
                        file.write_text("{")
                    elif end is not None:
                        file.write_text(json.dumps({"exit":124,"signal":None,"spawnFailed":False,"endedMs":end}))
                    expected = bool(oracle.execute(
                        "select ? <> 'absent' and not (? = 'present' and ? = 'terminal')",
                        (row["record"], row["record"], row["exit"]),
                    ).fetchone()[0])
                    self.assertEqual(row["expected"], expected)
                    self.assertEqual(PREFLIGHT["readiness_blocks"](marker, 200), expected)

if __name__ == "__main__":
    unittest.main()

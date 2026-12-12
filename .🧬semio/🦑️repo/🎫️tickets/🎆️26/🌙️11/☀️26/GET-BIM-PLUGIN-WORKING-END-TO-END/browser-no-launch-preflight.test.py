"""🧪️ Check browser preflight capacity decisions with SQLite."""
import importlib.util
import ctypes
from contextlib import closing, redirect_stdout
import io
from unittest.mock import patch
import json
from pathlib import Path
import sqlite3
import tempfile
import unittest

root = Path(__file__).parent
spec = importlib.util.spec_from_file_location("preflight", root / "browser-no-launch-preflight.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)

class PreflightTest(unittest.TestCase):
    def test_posix_live_pid_and_invalid_pid(self):
        if module.os.name != "nt":
            module.require_live_pid(module.os.getpid())
        with self.assertRaises(ValueError):
            module.require_live_pid(0)

    def test_windows_liveness_uses_query_handle_without_signal(self):
        class Call:
            def __init__(self, fn):
                self.fn = fn
            def __call__(self, *args):
                return self.fn(*args)
        closed = []
        class Kernel:
            OpenProcess = Call(lambda *args: 42)
            GetExitCodeProcess = Call(lambda handle, out: setattr(out._obj, "value", 259) or True)
            CloseHandle = Call(lambda handle: closed.append(handle) or True)
        with patch.object(module.os, "name", "nt"), patch.object(module.os, "kill", side_effect=AssertionError("signal used")), patch.object(ctypes, "WinDLL", return_value=Kernel(), create=True):
            module.require_live_pid(17)
        self.assertEqual(closed, [42])

    def test_publisher_owner_checks_directory_entry_before_queueing(self):
        with tempfile.TemporaryDirectory(dir=root / "🗑️generated") as temporary, closing(sqlite3.connect(":memory:")) as db:
            generated = Path(temporary)
            marker = generated / "browser-cold-launch.owner"
            db.execute("create table owners (name text primary key)")
            self.assertTrue(module.publisher_owner_available(generated))
            marker.write_text('{"pid":1}')
            db.execute("insert into owners values (?)", (marker.name,))
            expected = bool(db.execute("select not exists(select 1 from owners)").fetchone()[0])
            self.assertEqual(module.publisher_owner_available(generated), expected)
            marker.unlink()
            marker.mkdir()
            self.assertEqual(module.publisher_owner_available(generated), expected)
            marker.rmdir()
            db.execute("delete from owners")
            self.assertEqual(module.publisher_owner_available(generated), bool(db.execute("select not exists(select 1 from owners)").fetchone()[0]))

    def test_host_gate_uses_observed_capacity_with_resident_grants(self):
        rows = json.loads((root / "browser-no-launch-fixture.json").read_text())["hostCases"]
        with closing(sqlite3.connect(":memory:")) as db:
            for row in rows:
                with self.subTest(case=row["id"]):
                    expected = bool(db.execute(
                        "select ? = 'normal' and ? = 0 and not ? and ? <> 'running'",
                        (row["pressure"], row["swapOut"], row["hold"], row["collection"]),
                    ).fetchone()[0])
                    self.assertEqual(row["expected"], expected)
                    status = {
                        "host": {"pressure": row["pressure"], "swapOutMegabytesPerSecond": row["swapOut"]},
                        "disk": {"version": 1, "enabled": True, "volume": {"freeBytes": 24000},
                                 "thresholds": {"hardBytes": 14000}, "floor": {"lookaheadBytes": 5000},
                                 "gc": {"state": row["collection"]}},
                        "evaluation": {"headroomMegabytes": 5500, "reachableMegabytes": 6000},
                        "warden": {"hold": row["hold"]},
                        "grants": [{"label": label} for label in row["labels"]],
                        "waiters": [],
                    }
                    output = io.StringIO()
                    with (
                        patch("sys.argv", ["preflight"]),
                        patch.object(module, "publisher_owner_available", return_value=True),
                        patch.object(module, "live_hold", return_value={}),
                        patch.object(module, "frontend_proof", return_value={}),
                        patch.object(module, "workspace_proof", return_value={}),
                        patch.object(module.shutil, "which", return_value="repo"),
                        patch.object(module.subprocess, "check_output", return_value=json.dumps(status)),
                        redirect_stdout(output),
                    ):
                        self.assertEqual(module.main(), 0 if expected else 3)
                    result = json.loads(output.getvalue())
                    self.assertEqual(result["freshSnapshotSmoke"]["ok"], expected)
                    self.assertEqual(result["privatePublisher"]["ok"], expected)

    def test_capacity(self):
        rows = json.loads((root / "browser-no-launch-fixture.json").read_text())["cases"]
        db = sqlite3.connect(":memory:")
        for row in rows:
            oracle = bool(db.execute("select ? >= ? + ? and ? >= 2048 and ? >= 2048 and ? = 0", (row["free"], row["hard"], row["lookahead"], row["headroom"], row["reachable"], row["waiters"])).fetchone()[0])
            self.assertEqual(row["expected"], oracle, row["id"])
            self.assertEqual(module.capacity_decision(row["free"], row["hard"], row["lookahead"], row["headroom"], row["reachable"], row["waiters"], 2048), oracle, row["id"])
        db.close()

if __name__ == "__main__":
    unittest.main()

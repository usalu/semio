"""🧪 Verify same-file deduplication and exact frozen registry error binding."""
from pathlib import Path
import json
import runpy
import sqlite3
import sys
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
WATCHER = runpy.run_path(str(HERE / "watch-paid-cad-registry-recovery.py"))


class Recovery(unittest.TestCase):
    def test_exact_terminal_without_duplicate(self):
        exact = {"jobId": WATCHER["JOB"], "key": WATCHER["KEY"], "exit": "failed"}
        duplicate = {"jobId": "other", "key": WATCHER["KEY"].split("@")[0] + "@different"}
        cases = [
            ([], [], [exact], True),
            ([], [duplicate], [exact], False),
            ([duplicate], [], [exact], False),
            ([], [], [{**exact, "jobId": "other"}], False),
            ([], [], [{**exact, "exit": "ok"}], False),
            ([], [], [exact, exact], False),
        ]
        sql = """
          select
            (select count(*) from json_each(?)
              where json_extract(value,'$.jobId')=? and json_extract(value,'$.key')=?
                and json_extract(value,'$.exit')='failed') = 1
            and not exists(select 1 from json_each(?)
              where instr(json_extract(value,'$.key'),?) = 1)
        """
        with sqlite3.connect(":memory:") as oracle:
            for running, queued, finished, expected in cases:
                status = {"running":running,"queued":queued,"finished":finished}
                prefix = "test-file " + WATCHER["FILE"] + "#"
                result, = oracle.execute(sql,(json.dumps(finished),WATCHER["JOB"],WATCHER["KEY"],json.dumps(running + queued),prefix)).fetchone()
                self.assertEqual(bool(result), expected)
                self.assertEqual(WATCHER["exact_failure"](status), expected)

    def test_frozen_registry_failure(self):
        snapshot = "sha256:350899eac3fb27ed490c1ba968970f38c82b2a08459aae2d149e4530a76c673d"
        lines = [
            "Source snapshot sha256:350899eac3fb: test",
            "error[E0433]: cannot find `SnapshotReadRegistryHandle` in `snapshot_read`",
            "error[E0433]: cannot find `SnapshotReadRegistryHandle` in `snapshot_read`",
            'error: could not compile `semio-s-artifact-cad-cad-editor` (test "cad_editor_commands_lanes")',
        ]
        self.assertTrue(WATCHER["registry_failure"](lines, snapshot))
        self.assertFalse(WATCHER["registry_failure"](lines, "sha256:ffffffffffff"))
        self.assertFalse(WATCHER["registry_failure"](lines[1:], snapshot))
        self.assertFalse(WATCHER["registry_failure"](lines[0:2] + lines[3:], snapshot))
        custody = json.loads(WATCHER["CUSTODY"].read_bytes())
        with WATCHER["OLD_LOG"].open(encoding="utf-8", errors="replace") as actual:
            self.assertTrue(WATCHER["registry_failure"](actual, custody["snapshot"]))


if __name__ == "__main__":
    unittest.main()

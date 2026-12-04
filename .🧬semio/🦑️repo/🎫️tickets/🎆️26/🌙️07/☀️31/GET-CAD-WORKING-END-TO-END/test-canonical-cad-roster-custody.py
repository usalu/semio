"""🧪️ Bind canonical CAD browser verdicts to their authored roster."""

from contextlib import closing
import importlib.util
import io
import json
import sqlite3
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

TICKET = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("cad_smoke", TICKET / "smoke-canonical-cad.py")
SMOKE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(SMOKE)

class CadRosterCustody(unittest.TestCase):
    def test_receipt_must_use_the_roster_observed_before_launch(self):
        cases = json.loads((TICKET / "cad-canonical-roster-custody.json").read_text())
        with closing(sqlite3.connect(":memory:")) as oracle:
            for case in cases:
                with self.subTest(case=case["name"]), tempfile.TemporaryDirectory(dir=SMOKE.GENERATED) as folder:
                    output = Path(folder)
                    roster = output / "canonical-cad-surface-checks.json"
                    before = json.dumps(case["before"]).encode("utf-8")
                    after = (json.dumps(case["after"]) + case["trailing"]).encode("utf-8")
                    roster.write_bytes(before)
                    expected, = oracle.execute(
                        "select ? = ? and (select count(distinct value) from json_each(?)) = json_array_length(?)",
                        (before, after, before, before),
                    ).fetchone()
                    self.assertEqual(bool(expected), case["accepted"])

                    def run_browser(*_args, **kwargs):
                        Path(kwargs["env"]["SEMIO_CAD_JOURNEY_STARTED"]).write_text("17")
                        roster.write_bytes(after)
                        verdicts = [{"step": step, "pass": True} for step in case["after"]]
                        (output / "cad-journey.json").write_text(json.dumps(verdicts))
                        return SimpleNamespace(wait=lambda **_: 0)

                    with patch.object(SMOKE, "TICKET", output), patch.object(SMOKE.subprocess, "Popen", side_effect=run_browser) as start, patch.object(SMOKE, "stop"):
                        result = SMOKE.verify_browser("http://127.0.0.1:6020/", {}, {}, io.StringIO(), output)
                        self.assertEqual(result == 0, case["accepted"])
                        self.assertEqual(start.called, case["originalValid"])

if __name__ == "__main__":
    unittest.main()

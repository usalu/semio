import importlib.util
import io
import json
import sqlite3
from contextlib import redirect_stdout
from pathlib import Path
from unittest.mock import patch

root = Path(__file__).parent
spec = importlib.util.spec_from_file_location("preflight", root / "browser-no-launch-preflight-2217.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
cases = json.loads((root / "browser-no-launch-2217.vectors.json").read_text())["cases"]
disk = {"version": 1, "enabled": True, "volume": {"freeBytes": 6000}, "thresholds": {"hardBytes": 4000}, "floor": {"lookaheadBytes": 1000}, "gc": {"state": "idle"}}
with sqlite3.connect(":memory:") as db:
    for case in cases:
        host = {"pressure": "normal", "swapOutMegabytesPerSecond": case["swapOut"]}
        status = {"disk": disk if case["disk"] else None, "host": host, "warden": case["warden"],
                  "evaluation": {"headroomMegabytes": 3000, "reachableMegabytes": 3000}, "waiters": []}
        out = io.StringIO()
        with (patch.object(module.shutil, "which", return_value="repo"),
              patch.object(module.subprocess, "check_output", return_value=json.dumps(status)),
              patch.object(module, "live_hold", return_value={}),
              patch.object(module, "frontend_proof", return_value={}),
              patch.object(module, "workspace_proof", return_value={}),
              patch.object(module, "publisher_owner_available", return_value=True),
              redirect_stdout(out)):
            code = module.main()
        actual = json.loads(out.getvalue())
        assert actual["advisoryOnly"] is True
        if not case["disk"]:
            assert code == 3 and actual["capacity"] == {"ok": False, "reason": "Current enforced disk observation is unavailable"}, actual
            assert "freshSnapshotSmoke" not in actual and "privatePublisher" not in actual
        else:
            expected = bool(db.execute("SELECT ? = 0 AND NOT ?", (case["swapOut"], (case["warden"] or {}).get("hold", False))).fetchone()[0])
            assert expected is case["launch"], case
            assert actual["freshSnapshotSmoke"]["ok"] is expected
            assert actual["privatePublisher"]["ok"] is expected
            assert code == (0 if expected else 3), actual
        print(case["name"])

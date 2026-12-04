"""🧪 Check five source-bound proofs and publication identity refusals."""
import json
import os
from pathlib import Path
import runpy
import sys
from tempfile import TemporaryDirectory
from unittest.mock import patch

ticket = Path(__file__).resolve().parent
module = runpy.run_path(str(ticket / "acceptance-five-components.py"))
case = json.loads((ticket / "acceptance-five-cases.json").read_text())
main = module["main"]
state = main.__globals__
rows = module["components"]()
assert [row["pluginId"] for row in rows] == case["components"]

with TemporaryDirectory(dir=ticket / "🗑️generated", prefix="five-test-") as temporary:
    generated = Path(temporary)
    snapshot = generated / "snapshot"
    (generated / "acceptance-source-test.json").write_text(json.dumps({"snapshotRoot": str(snapshot)}))
    with patch.dict(state, {"GENERATED": generated}), patch.object(sys, "argv", ["test", "proof", "test"]):
        calls = []
        with patch("subprocess.run", side_effect=lambda command, check: calls.append(command)):
            main()
        assert len(calls) == 5
        for row, command in zip(rows, calls):
            assert command[command.index("--cwd") + 1] == str(snapshot / row["workspace"])
            assert command[command.index("--artifact") + 1].endswith(row["packageName"].replace("-", "_") + ".wasm")
            assert "native-test" in command[command.index("--artifact") + 1]
        with patch("subprocess.run", side_effect=RuntimeError("proof failed")):
            try:
                main()
                raise AssertionError("Failed proof was accepted")
            except RuntimeError:
                pass
    for row in rows:
        (generated / f"test-{row['pluginId']}-identity.value").write_text(case["identity"])
    with patch.dict(state, {"GENERATED": generated}), patch.dict(os.environ, {"BUN_BINARY": "bun"}), patch.object(sys, "argv", ["test", "verify", "test"]):
        with patch("subprocess.check_output", return_value=case["identity"]) as verify:
            main()
            assert verify.call_count == 5
        with patch("subprocess.check_output", return_value="0" * 64 + " " + "1" * 64):
            try:
                main()
                raise AssertionError("Changed identity was accepted")
            except ValueError:
                pass
print("Five-component proof and identity checks passed")

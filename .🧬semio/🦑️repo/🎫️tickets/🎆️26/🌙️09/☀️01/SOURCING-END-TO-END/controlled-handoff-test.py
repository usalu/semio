"""🧪 Exercise the handoff decision seam without signals or subprocesses."""
import copy
from hashlib import sha256
import importlib.util
import json
from pathlib import Path
import unittest

HERE = Path(__file__).parent
spec = importlib.util.spec_from_file_location("handoff", HERE / "controlled-handoff.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class HandoffTest(unittest.TestCase):
    def test_cases(self):
        old = {key: "1" * 64 for key in module.IDS}
        current = dict(old, sourcing="2" * 64)
        support = "4" * 64
        receipt = {key: sha256((support + value).encode()).hexdigest() for key, value in current.items()}
        evidence = {"exit": "0\n", "marker_lines": [module.MARKER], "lease": module.LEASE, "birth": module.BIRTH, "child_verified": True, "baseline": old, "current": current, "receipt": receipt, "support": support}
        for case in json.loads((HERE / "controlled-handoff-cases.json").read_text()):
            with self.subTest(case=case["name"]):
                e = copy.deepcopy(evidence)
                change = case["change"]
                if change == "exit": e["exit"] = "1\n"
                if change == "marker": e["marker_lines"] = [module.MARKER.replace("81747", "81748")]
                if change == "lease": e["lease"]["port"] += 1
                if change == "birth": e["birth"] = "different"
                if change == "child": e["child_verified"] = False
                if change == "stale": e["current"]["sourcing"] = old["sourcing"]
                if change == "receipt": e["receipt"]["sourcing"] = "3" * 64
                if change == "roster": del e["current"]["sourcing-module-beams"]
                calls = []
                result = module.handoff(lambda: e, lambda pid: calls.append(("terminate", pid)), lambda: change != "drain", lambda: calls.append(("launch",)), lambda: None, attempts=2)
                self.assertEqual(result, case["expected"])
                self.assertEqual(calls, [] if result == "refused" else [("terminate", 81747)] + ([("launch",)] if result == "launched" else []))


if __name__ == "__main__": unittest.main()

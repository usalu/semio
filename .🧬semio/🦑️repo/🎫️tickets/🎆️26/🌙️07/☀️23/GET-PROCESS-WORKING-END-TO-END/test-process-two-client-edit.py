"""🧪 Exercise the Process collaboration gate with portable report vectors."""

import copy
import importlib.util
import json
from pathlib import Path
import unittest

TICKET = Path(__file__).parent
SPEC = importlib.util.spec_from_file_location("process_collaboration", TICKET / "run-process-two-client-edit.py")
GATE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(GATE)
VECTORS = json.loads((TICKET / "process-two-client-edit.json").read_text(encoding="utf-8"))


class ProcessCollaborationTest(unittest.TestCase):
    def test_receipt_vectors(self):
        for case in VECTORS["cases"]:
            with self.subTest(case=case["name"]):
                report = copy.deepcopy(VECTORS["report"])
                parent = report
                for field in case["path"][:-1]:
                    parent = parent[field]
                if case["path"]:
                    parent[case["path"][-1]] = case["value"]
                arguments = (report, report["hub"], report["serves"][0], "process-edit")
                if case["accepted"]:
                    receipt = GATE.verify_report(*arguments)
                    self.assertEqual(receipt["artifactId"], "document")
                    self.assertEqual(receipt["steps"], {"a": "stage-a", "b": "stage-b"})
                else:
                    with self.assertRaises((ValueError, KeyError, TypeError)):
                        GATE.verify_report(*arguments)

    def test_reconnect_receipt_vectors(self):
        vectors = json.loads((TICKET / "process-two-client-reconnect.json").read_text(encoding="utf-8"))
        for case in vectors["cases"]:
            with self.subTest(case=case["name"]):
                report = copy.deepcopy(vectors["report"])
                parent = report
                for field in case["path"][:-1]:
                    parent = parent[field]
                if case["path"]:
                    parent[case["path"][-1]] = case["value"]
                arguments = (report, report["hub"], report["serves"][0], "process-reconnect")
                if case["accepted"]:
                    receipt = GATE.verify_reconnect_report(*arguments)
                    self.assertEqual(receipt["steps"], {"a": "step-reconnected-a", "b": "step-offline-b"})
                    self.assertEqual(receipt["frontiers"], [4, 5, 5, 6])
                else:
                    with self.assertRaises((ValueError, KeyError, TypeError)):
                        GATE.verify_reconnect_report(*arguments)

    def test_launch_contract(self):
        provision, verify = GATE.commands("http://127.0.0.1:6030", "http://127.0.0.1:6031", "process-edit", TICKET, Path("opaque-capability"))
        self.assertEqual(provision[:4], ["repo", "./📜️script.ts", "dev", "hub"])
        self.assertEqual(verify[:4], ["repo", "run", "@semio-tech/framework-os-dev:two-human", "--"])
        self.assertEqual(provision[-2:], ["--packages", "stdio,gis,space,process"])
        self.assertEqual(verify[verify.index("--kinds") + 1], "3d.process")
        self.assertEqual(verify[verify.index("--journey") + 1], "edit")
        self.assertEqual(verify[verify.index("--admin-capability") + 1], "opaque-capability")
        witness = Path(verify[verify.index("--edit-witness-module") + 1])
        self.assertFalse(witness.is_absolute())
        self.assertEqual(GATE.ROOT / witness, GATE.WITNESS)
        self.assertNotIn("--users", verify)

    def test_hub_capacity_reservation_preserves_the_native_command(self):
        command = ["repo", "./📜️script.ts", "dev", "hub", "http://127.0.0.1:6030"]
        self.assertEqual(GATE.hub_command(command, None), command)
        self.assertEqual(GATE.hub_command(command, 2560),
                         ["repo", "capacity", "run", "--memory=2560", "--", *command])

    def test_reconnect_launch_contract(self):
        _, verify = GATE.commands("http://127.0.0.1:6030", "http://127.0.0.1:6031", "process-reconnect",
                                  TICKET, Path("opaque-capability"), journey="reconnect")
        self.assertEqual(verify[verify.index("--journey") + 1], "reconnect")
        self.assertEqual(verify[verify.index("--kinds") + 1], "3d.process")


    def test_both_journeys_share_one_hub_and_have_separate_receipts(self):
        provision, browsers = GATE.plan("http://127.0.0.1:6030", "http://127.0.0.1:6031", "process-both",
                                        TICKET, Path("opaque-capability"), journey="both")
        self.assertEqual(provision[-2:], ["--packages", "stdio,gis,space,process"])
        self.assertEqual([row[0] for row in browsers], ["edit", "reconnect"])
        for journey, tag, output, verify in browsers:
            self.assertEqual(verify[verify.index("--journey") + 1], journey)
            self.assertEqual(verify[verify.index("--hub") + 1], provision[4])
            self.assertEqual(output / tag, TICKET / "process-both" / journey)


if __name__ == "__main__":
    unittest.main()

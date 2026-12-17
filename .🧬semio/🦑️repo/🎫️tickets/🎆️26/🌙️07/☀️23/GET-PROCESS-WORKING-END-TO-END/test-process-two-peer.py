"""🧪 Exercise the Process two-peer receipt gate with the portable vectors (the independent Ajv/oracle runner is test-process-two-peer.mjs)."""

import copy
import importlib.util
import json
from pathlib import Path
import unittest

TICKET = Path(__file__).parent
SPEC = importlib.util.spec_from_file_location("process_two_peer", TICKET / "run-process-two-peer.py")
GATE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(GATE)
VECTORS = json.loads((TICKET / "process-two-peer-receipts.json").read_text(encoding="utf-8"))
REFUSED = (ValueError, KeyError, TypeError)


def mutated(group, case):
    report = copy.deepcopy(VECTORS[group]["report"])
    for edit in [{"path": case["path"], "value": case["value"]}, *case.get("also", [])]:
        if not edit["path"]:
            continue
        parent = report
        for field in edit["path"][:-1]:
            parent = parent[field]
        parent[edit["path"][-1]] = edit["value"]
    return report


class ProcessTwoPeerTest(unittest.TestCase):
    def run_group(self, group, verify):
        for case in VECTORS[group]["cases"]:
            with self.subTest(case=case["name"]):
                report = mutated(group, case)
                arguments = (report, report["hub"], report["serves"][0], report["tag"], case.get("locale", VECTORS[group].get("locale", "de" if group == "concurrent" else "en")))
                if case["accepted"]:
                    verify(*arguments)
                else:
                    with self.assertRaises(REFUSED):
                        verify(*arguments)

    def test_concurrent_receipt_vectors(self):
        self.run_group("concurrent", GATE.verify_concurrent_report)
        receipt = GATE.verify_concurrent_report(mutated("concurrent", VECTORS["concurrent"]["cases"][0]), "http://127.0.0.1:6030", "http://127.0.0.1:6031", "concurrent-de", "de")
        self.assertEqual((receipt["frontiers"], receipt["steps"]), ([4, 6], ["step-a", "step-b"]))

    def test_cross_undo_receipt_vectors(self):
        self.run_group("crossUndo", lambda report, hub, serve, tag, locale: GATE.verify_plain_report(report, hub, serve, tag, "cross-undo", locale))

    def test_the_matrix_covers_every_journey_in_both_locales_once(self):
        runs = GATE.plan("http://hub", "http://serve", Path("out"), Path("cap"), journeys=list(GATE.JOURNEYS), locales=GATE.LOCALES)
        self.assertEqual([(journey, locale) for journey, locale, _, _ in runs], [(j, l) for j in ("edit", "cross-undo", "concurrent", "reconnect") for l in ("en", "de")])
        self.assertEqual(len({tag for _, _, tag, _ in runs}), len(runs))
        for journey, locale, tag, command in runs:
            self.assertEqual(command[command.index("--locale") + 1], locale)
            self.assertEqual(command[command.index("--journey") + 1], journey)
            self.assertEqual("--edit-witness-module" in command, GATE.JOURNEYS[journey]["witness"] is not None)

    def test_selection_refuses_unknown_and_duplicate_names(self):
        self.assertEqual(GATE.selection("edit,concurrent", GATE.JOURNEYS, "journey"), ["edit", "concurrent"])
        for bad in ("nope", "edit,edit"):
            with self.assertRaises(ValueError):
                GATE.selection(bad, GATE.JOURNEYS, "journey")


if __name__ == "__main__":
    unittest.main()

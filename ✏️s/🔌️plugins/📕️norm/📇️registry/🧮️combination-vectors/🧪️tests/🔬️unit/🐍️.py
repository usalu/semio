"""🧪️ Unit tests of the combination vectors: the hand arithmetic, the enumeration oracle and the vectors agree; `jsonschema` judges the document and `anastruct` the characteristic effects as independent third parties.

Run: `.venv/bin/python -I <this file>`.
"""

import ast
import importlib.util
import json
import operator
import pathlib
import sys
import unittest

import jsonschema
from anastruct import SystemElements

sys.dont_write_bytecode = True
ROOT = pathlib.Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("combination_vectors", ROOT / "🔮️oracles" / "🐍️.py")
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)
DOCUMENTS = [json.loads(path.read_text(encoding="utf8")) for path in oracle.VECTORS]
CASES = [case for document in DOCUMENTS for case in document["cases"]]
ANSWERS = {case["id"]: oracle.evaluate(case, document["factors"]) for document in DOCUMENTS for case in document["cases"]}
OPERATORS = {ast.Add: operator.add, ast.Sub: operator.sub, ast.Mult: operator.mul, ast.Div: operator.truediv}


def arithmetic(text):
    """🔢️ Value of a hand calculation made of numbers, + − * / and parentheses."""
    def value(node):
        if isinstance(node, ast.BinOp):
            return OPERATORS[type(node.op)](value(node.left), value(node.right))
        if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.USub):
            return -value(node.operand)
        assert isinstance(node, ast.Constant), text
        return node.value
    return value(ast.parse(text, mode="eval").body)


def third_party(system, shape, kind, at):
    """🏛️ The same effect from an anastruct frame whose nodes sit on every section, support and load border."""
    if shape["kind"] == "axial" or kind == "axial":
        return shape["value"] if shape["kind"] == kind else 0.0
    borders = {0.0, float(system["length"]), float(at), *map(float, system["supports"]), *(float(shape[key]) for key in ("from", "to", "at") if key in shape)}
    xs = sorted(borders)
    frame = SystemElements(EA=1e9, EI=1e6)
    for a, b in zip(xs, xs[1:]):
        frame.add_element([[a, 0], [b, 0]])
    node = {x: index + 1 for index, x in enumerate(xs)}
    if system["kind"] == "beam":
        frame.add_support_hinged(node[system["supports"][0]])
        frame.add_support_roll(node[system["supports"][1]])
    else:
        frame.add_support_fixed(node[system["supports"][0]])
    if shape["kind"] == "point":
        frame.point_load(node[shape["at"]], Fy=-shape["value"])
    else:
        for index, (a, b) in enumerate(zip(xs, xs[1:])):
            if a >= shape["from"] and b <= shape["to"]:
                frame.q_load(-shape["value"], index + 1)
    frame.solve()
    if kind == "reaction":
        return abs(frame.get_node_results_system(node[at])["Fy"])
    after = next(index for index, x in enumerate(xs) if x == at)
    result = frame.get_element_results(after + 1, verbose=True)
    return abs(float(result["M" if kind == "moment" else "Q"][0]))


class Vectors(unittest.TestCase):
    def test_document_follows_the_schema(self):
        schema = json.loads((ROOT / "🧬️schema" / "🔣️.json").read_text(encoding="utf8"))
        jsonschema.Draft202012Validator.check_schema(schema)
        for document in DOCUMENTS:
            jsonschema.validate(document, schema)
        self.assertEqual(len(ANSWERS), len(CASES), "case ids are unique")

    def test_characteristic_effects_agree_with_statics_and_anastruct(self):
        for case in CASES:
            for effect in case["effects"]:
                for load in case["loads"]:
                    label = (case["id"], effect["id"], load["id"])
                    written = effect["characteristic"][load["id"]]
                    self.assertAlmostEqual(written, ANSWERS[case["id"]]["characteristic"][effect["id"]][load["id"]], 9, label)
                    self.assertAlmostEqual(abs(written), abs(third_party(case["system"], load["shape"], effect["kind"], effect["at"])), 6, label)

    def test_hand_arithmetic_agrees_with_enumeration(self):
        for case in CASES:
            for expected, answer in zip(case["situations"], ANSWERS[case["id"]]["situations"]):
                rows = [(name, side, expected["effects"][name][side], answer["effects"][name][side]) for name in answer["effects"] for side in ("max", "min")]
                rows += [(name, "max", expected["interactions"][name], answer["interactions"][name]) for name in answer["interactions"]]
                self.assertEqual((set(expected["effects"]), set(expected["interactions"])), (set(answer["effects"]), set(answer["interactions"])))
                for name, side, hand, ours in rows:
                    label = (case["id"], expected["situation"], name, side)
                    self.assertAlmostEqual(arithmetic(hand["hand"]), hand["value"], 9, label)
                    self.assertAlmostEqual(hand["value"], ours["value"], 9, label)
                    self.assertEqual(hand["leading"], ours["leading"], label)
                    self.assertEqual(set(hand["factors"]), set(ours["factors"]), label)
                    for load, factor in hand["factors"].items():
                        self.assertAlmostEqual(factor, ours["factors"][load], 9, (*label, load))
                self.assertEqual(set(expected["utilisations"]), set(expected["resistances"]))
                for name, utilisation in expected["utilisations"].items():
                    self.assertAlmostEqual(utilisation, answer["utilisations"][name], 9, (case["id"], name))

    def test_every_trap_differs_from_the_right_result(self):
        for case in CASES:
            self.assertTrue({trap["pattern"] for trap in case["traps"]} <= set(case["patterns"]), case["id"])
            for trap in case["traps"]:
                situation = next(item for item in case["situations"] if item["situation"] == trap["situation"])
                right = situation["utilisations"][trap["target"]] if trap["side"] == "utilisation" else (situation["effects"].get(trap["target"], {}).get(trap["side"]) or situation["interactions"][trap["target"]])["value"]
                self.assertAlmostEqual(arithmetic(trap["hand"]), trap["value"], 9, case["id"])
                self.assertGreater(abs(trap["value"] - right), 1e-3, (case["id"], trap["target"]))

    def test_the_five_requested_patterns_have_a_trap(self):
        self.assertTrue({1, 2, 3, 5, 6} <= {trap["pattern"] for case in CASES for trap in case["traps"]})


if __name__ == "__main__":
    unittest.main()

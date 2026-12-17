"""🧪 Cross-check the EN 1998 input schema against its native vocabulary."""
from collections import Counter
import json
from pathlib import Path
import re
import unittest

import jsonschema

CATALOGUE = Path(__file__).resolve().parents[2]
ROOT = next(parent for parent in CATALOGUE.parents if (parent / "✏️s").is_dir())
SCHEMA = ROOT / "✏️s/🔌️plugins/📕️norm/⚖️compliance/🧰️design-case/🧬️schema/🔣️.json"
INPUTS = CATALOGUE / "📚️inputs"

class InputSchemaParity(unittest.TestCase):
    def test_schema_and_native_keys(self):
        vocabulary = json.loads((INPUTS / "🔣️.json").read_text())
        schema = json.loads(SCHEMA.read_text())
        jsonschema.Draft7Validator(schema).validate(vocabulary)
        native = (INPUTS / "🦀️.rs").read_text()
        lines = re.findall(r'InputSpec::(?:number|choice|text)\("[^"\n]+"[^\n]*', native)
        native_keys = {re.match(r'InputSpec::\w+\("([^"]+)"', line)[1] for line in lines}
        json_keys = {item["key"] for item in vocabulary["inputs"]}
        self.assertEqual(native_keys, json_keys)
        native_rows = []
        for line in lines:
            match = re.match(r'InputSpec::(\w+)\("([^"]+)", "([^"]+)", "([^"]+)"', line)
            self.assertIsNotNone(match, line)
            kind, key, en, de = match.groups()
            scope = re.search(r'\.scope\("([^"]*)"\)', line)
            native_rows.append((key, scope[1] if scope else "", kind, en, de))
        schema_rows = [(row["key"], row["scope"], row["kind"], row["en"], row["de"]) for row in vocabulary["inputs"]]
        self.assertEqual(Counter(native_rows), Counter(schema_rows))

    def test_catalogue_evaluators_have_native_owners(self):
        catalogue = (CATALOGUE / "🦀️.rs").read_text()
        directory = CATALOGUE / "🧮️evaluators"
        root = (directory / "🦀️.rs").read_text()
        modules = dict((name, path) for path, name in re.findall(
            r'#\[path\s*=\s*"([^"]+)"\]\s*(?:pub\s+)?mod\s+(\w+);', root
        ))
        owners = {"": root}
        for name, path in modules.items():
            source = directory / path
            self.assertTrue(source.is_file(), f"Missing evaluator module {name}: {source}")
            owners[name] = source.read_text()
        entries = re.findall(r'Entry \{ id: "([^"]+)"[^\n]*?eval: evaluators::([\w:]+)', catalogue)
        self.assertEqual(len(entries), catalogue.count("eval: evaluators::"))
        self.assertTrue(entries)
        for case, evaluator in entries:
            module, _, function = evaluator.rpartition("::")
            self.assertIn(module, owners, f"{case} references undeclared module {module}")
            self.assertIsNotNone(re.search(rf"(?m)^pub fn {re.escape(function)}\(", owners[module]),
                                 f"{case} references missing evaluator {evaluator}")

    def test_frp_fields_match_native_contract(self):
        vocabulary = json.loads((INPUTS / "🔣️.json").read_text())
        native = (INPUTS / "🦀️.rs").read_text()
        lines = re.findall(r'InputSpec::(?:number|choice)\("(?:conf_|cyclic_frp_)[^\n]*', native)
        rows = {(item["key"], item["scope"]): item for item in vocabulary["inputs"] if item["key"].startswith(("conf_", "cyclic_frp_"))}
        self.assertEqual(len(lines), len(rows))
        expected = {"cyclic_frp_basis", "cyclic_frp_width", "cyclic_frp_height", "cyclic_frp_depth", "cyclic_frp_length", "cyclic_frp_thickness", "cyclic_frp_ultimate", "cyclic_frp_factor"}
        self.assertEqual({key for key, scope in rows if scope == "C98-56"}, expected)
        self.assertEqual({(item["key"], item["scope"]) for item in vocabulary["inputs"] if item["scope"] == "C98-56" and item["key"].startswith("frp_")}, {(key, "C98-56") for key in ("frp_assessment_id", "frp_member_ref", "frp_source")})
        for line in lines:
            head = re.match(r'InputSpec::(number|choice)\("([^"]+)", "([^"]+)", "([^"]+)"', line)
            self.assertIsNotNone(head, line)
            kind, key, en, de = head.groups()
            scope = re.search(r'\.scope\("([^"]+)"\)', line)[1]
            row = rows[(key, scope)]
            self.assertEqual((row["kind"], row["en"], row["de"]), (kind, en, de), key)
            self.assertEqual(row["scope"], scope, key)
            self.assertEqual(row["confidence"], "high", key)
            if kind == "number":
                self.assertEqual(row["unitId"], re.search(r'UnitId::(\w+)', line)[1], key)
                self.assertEqual(row["unit"], {"Millimetre": "mm", "NewtonPerSquareMillimetre": "N/mm²", "One": "1"}[row["unitId"]], key)
                self.assertEqual(row["example"], float(re.search(r'\.example\(([^)]+)\)', line)[1]), key)
            else:
                self.assertEqual(row["example"], re.search(r'\.example_text\("([^"]+)"\)', line)[1], key)
                choices = [dict(zip(("value", "en", "de"), c)) for c in re.findall(r'InputChoice::new\("([^"]+)", "([^"]+)", "([^"]+)"\)', line)]
                self.assertEqual(row["choices"], choices, key)

if __name__ == "__main__":
    unittest.main()

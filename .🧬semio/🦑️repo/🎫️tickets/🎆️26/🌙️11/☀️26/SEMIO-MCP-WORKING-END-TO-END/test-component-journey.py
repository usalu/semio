#!/usr/bin/env python3
"""🧪 Check declaration taxonomy and evidence rejection without a live gateway."""
import copy
from contextlib import closing, redirect_stdout
import importlib.util
from io import StringIO
import json
import runpy
import sqlite3
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.dont_write_bytecode = True
here = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("component_journey", here / "component-journey.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
fixture = json.loads((here / "journey-fixture.json").read_text(encoding="utf-8"))


class JourneyTest(unittest.TestCase):
    def test_window_action_provenance_matches_sqlite_oracle(self):
        data = json.loads((here / "window-action-inventory-fixture.json").read_text(encoding="utf-8"))
        rows = module.declarations({"manifest": data["manifest"]})["commands"]
        actual = [(row["id"], row["appId"], row.get("windowKindId")) for row in rows]
        with closing(sqlite3.connect(":memory:")) as db:
            db.execute("create table observed(id text, app text, window text)")
            db.executemany("insert into observed values (?,?,?)", actual)
            expected = db.execute("select json_extract(value,'$[0]'), json_extract(value,'$[1]'), json_extract(value,'$[2]') from json_each(?) order by 1,2,3", (json.dumps(data["expected"]),)).fetchall()
            observed = db.execute("select id, app, window from observed order by 1,2,3").fetchall()
            self.assertEqual(observed, expected)
            self.assertEqual(db.execute("select count(*) from observed where id='sample.first.open'").fetchone()[0], 3)

    def test_inventory_oracle_groups_qualified_ids_in_both_registry_shapes(self):
        data = json.loads((here / "window-action-inventory-fixture.json").read_text(encoding="utf-8"))
        plugin = {"pluginId": data["manifest"]["pluginId"]}
        inventory = {"publishers": [{**plugin, **module.declarations(data), "descriptorSource": "authored"}]}
        with tempfile.TemporaryDirectory(dir=module.GENERATED) as directory:
            root = Path(directory)
            matrix, registry = root / "matrix.json", root / "registry.json"
            matrix.write_text(json.dumps(inventory), encoding="utf-8")
            for shape in ([plugin], {"plugins": [plugin]}):
                registry.write_text(json.dumps(shape), encoding="utf-8")
                output = StringIO()
                with patch.object(sys, "argv", ["oracle", str(matrix), str(registry)]), redirect_stdout(output):
                    runpy.run_path(str(here / "component-authored-inventory-oracle.py"), run_name="__main__")
                counts = json.loads(output.getvalue())
                self.assertEqual(counts["commands"], len(data["expected"]))
                self.assertEqual(counts["qualifiedIdsWithMultipleDeclarations"], 1)

    def test_exact_prepared_actor_matches_launch_observation(self):
        abc_sha256 = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        with tempfile.TemporaryDirectory(dir=module.GENERATED) as directory:
            root = Path(directory)
            binary = root / "gateway"
            for name in (binary.name, "🔣️.json", "📦️component.wasm", "📦️actor.semio"):
                (root / name).write_bytes(b"abc")
            model = {"root": directory, "preparedActor": {"imageBytes": 3, "imageSha256": abc_sha256}}
            expected = dict.fromkeys((
                "executableSha256", "descriptorSha256", "componentSha256", "preparedActorSha256",
            ), abc_sha256)
            self.assertEqual(module.launch_digests(binary, model), expected)
            held = module.snapshot_model(model, root / "retained")
            (root / "📦️component.wasm").unlink()
            self.assertEqual(module.launch_digests(binary, held), expected)
            (root / "retained" / "📦️actor.semio").write_bytes(b"xyz")
            with self.assertRaisesRegex(ValueError, "prepared actor bytes"):
                module.launch_digests(binary, held)

    def test_unpublished_publisher_has_authored_inventory(self):
        crate = "🌎️hub/🧩️compositions/🀄️wfc/🧩️component/📦️packages/🦀️rust"
        result = module.inventory_for({"pluginId": "wfc", "cratePath": crate, "modelState": "missing"})
        self.assertEqual(result["descriptorSource"], "authored")
        self.assertEqual(result["modelState"], "missing")
        self.assertTrue(result["commands"])
        self.assertTrue(result["windows"])
        self.assertTrue(all(row["coverage"] == "uncovered" for row in result["commands"] + result["windows"]))

    def test_inventory_keeps_domains_separate(self):
        result = module.declarations(fixture)
        ids = {row["id"] for row in result["commands"]}
        self.assertIn(module.NOTE_ID, ids)
        self.assertIn("note.cmd.global", ids)
        self.assertIn("note.s.note.note@1/*#editor.mode.edit.activate", ids)
        self.assertEqual(len(result["windows"]), 1)
        self.assertEqual(result["selections"][0]["interactionId"], "blocks")
        self.assertTrue(all(row["coverage"] == "uncovered" for rows in result.values() for row in rows))

    def test_exact_input_and_terminal_success_are_required(self):
        case = module.CASES["note-add-block"]
        module.verify_case_records(case, fixture["records"])
        for change in ("input", "owner", "status", "summary", "duplicate"):
            records = copy.deepcopy(fixture["records"])
            if change == "input": records[0]["call"]["arguments"]["input"] = {}
            if change == "owner": records[1]["reply"]["capabilityId"] = "other"
            if change == "status": records[1]["reply"]["status"] = "FAILED"
            if change == "summary": records[-1]["summary"]["verdict"] = "FAIL"
            if change == "duplicate": records.insert(1, copy.deepcopy(records[1]))
            with self.subTest(change=change), self.assertRaises(ValueError):
                module.verify_case_records(case, records)

    def test_bim_case_requires_authored_workset_input(self):
        case = module.CASES["bim-create-workset"]
        records = copy.deepcopy(fixture["records"])
        records[0]["reply"]["capabilityId"] = case["capability"]
        records[1]["reply"]["capabilityId"] = case["capability"]
        records[0]["call"]["arguments"]["input"] = {"kind": "workset", "name": "MCP verification 123"}
        module.verify_case_records(case, records)
        records[0]["call"]["arguments"]["input"]["name"] = "MCP verification "
        with self.assertRaises(ValueError):
            module.verify_case_records(case, records)


if __name__ == "__main__":
    unittest.main()

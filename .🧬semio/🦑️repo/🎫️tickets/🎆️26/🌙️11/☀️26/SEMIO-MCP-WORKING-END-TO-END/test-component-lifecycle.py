#!/usr/bin/env python3
"""🧪 Exercise lifecycle ownership and evidence checks without launching a gateway."""
import copy
import importlib.util
import json
from pathlib import Path
import sys
import unittest

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("component_lifecycle", HERE / "component-lifecycle.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
fixture = json.loads((HERE / "lifecycle-fixture.json").read_text(encoding="utf-8"))


class LifecycleTest(unittest.TestCase):
    def test_exact_owner_and_nonempty_canonical_pair(self):
        editor = module.select_editor(fixture["descriptor"])
        self.assertEqual(editor, {"appId": "p.editor", "artifactKind": "p.document"})
        self.assertEqual(module.verify(fixture["replies"], "p", "p.editor", "p.document", "fixture")["packBytes"], 1)
        for change in ("owner", "validation", "snapshot", "order"):
            rows = copy.deepcopy(fixture["replies"])
            if change == "owner": rows[1]["reply"]["sessionDocument"]["pluginId"] = "other"
            if change == "validation": rows[2]["reply"]["valid"] = False
            if change == "snapshot": rows[3]["reply"]["untrusted"]["content"]["packBase64"] = ""
            if change == "order": rows.reverse()
            with self.subTest(change=change), self.assertRaises((ValueError, KeyError)):
                module.verify(rows, "p", "p.editor", "p.document", "fixture")

    def test_ambiguous_editor_is_blocked(self):
        descriptor = copy.deepcopy(fixture["descriptor"])
        descriptor["manifest"]["apps"].append({"id": "p.other", "role": "editor", "dialect": {"artifactKind": "p.document"}})
        with self.assertRaises(ValueError):
            module.select_editor(descriptor)
        selected = module.select_editor(descriptor, "p.editor")
        self.assertEqual(selected, {"appId": "p.editor", "artifactKind": "p.document"})
        with self.assertRaises(ValueError):
            module.select_editor(descriptor, "p.viewer")
        replies = copy.deepcopy(fixture["replies"])
        replies[0]["reply"]["kind"] = "p.editor"
        self.assertEqual(module.verify(replies, "p", "p.editor", "p.document", "fixture", "p.editor")["artifactKind"], "p.document")


if __name__ == "__main__":
    unittest.main()

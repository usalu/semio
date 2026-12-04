"""🧪 Exercise descriptor-to-acceptance inventory drift detection."""
import copy
import importlib.util
import json
from pathlib import Path
import unittest

TICKET = Path(__file__).parent
SPEC = importlib.util.spec_from_file_location("process_inventory", TICKET / "validate-process-inventory.py")
INVENTORY = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(INVENTORY)


class InventoryTest(unittest.TestCase):
    def setUp(self):
        self.manifest = json.loads(INVENTORY.DESCRIPTOR.read_text(encoding="utf-8"))["manifest"]
        self.audit = INVENTORY.INVENTORY.read_text(encoding="utf-8")

    def test_current_descriptor_matches(self):
        self.assertEqual(INVENTORY.check(self.manifest, self.audit),
                         {"editor": {"actions": 52, "commands": 19}, "viewer": {"actions": 6, "commands": 2}})

    def test_process_shortcuts_are_exercised_by_role(self):
        scenarios = {role: [step for name in names for step in json.loads(
            (TICKET / f"process-actions-{name}.json").read_text(encoding="utf-8")
        )] for role, names in INVENTORY.SHORTCUT_SCENARIOS.items()}
        self.assertEqual(INVENTORY.check_shortcuts(self.manifest, scenarios), {"editor": 11, "viewer": 1})
        scenarios["viewer"] = [step for step in scenarios["viewer"] if "Mod+c" not in step.get("keys", [])]
        with self.assertRaisesRegex(ValueError, r"viewer.*mod\+c"):
            INVENTORY.check_shortcuts(self.manifest, scenarios)

    def test_untracked_new_action_fails(self):
        manifest = copy.deepcopy(self.manifest)
        manifest["apps"][0]["actions"].append({"id": "untrackedAction"})
        with self.assertRaisesRegex(ValueError, "untrackedAction"):
            INVENTORY.check(manifest, self.audit)

    def test_missing_and_duplicate_rows_fail(self):
        for replacement in ("", "`recordTutorial`, `recordTutorial`"):
            with self.subTest(replacement=replacement):
                audit = self.audit.replace("`recordTutorial`", replacement, 1)
                with self.assertRaisesRegex(ValueError, "recordTutorial"):
                    INVENTORY.check(self.manifest, audit)


if __name__ == "__main__":
    unittest.main()

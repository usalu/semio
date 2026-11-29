"""📸 A long render can read the staffage sources (exporter, schema, catalog) from a frozen snapshot instead of the live tree."""

import importlib
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

S = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🧍️staffage.🐍️")
CASE = json.loads(Path(__file__).with_name("🔣️snapshot.json").read_text(encoding="utf-8"))
PROBE = "import importlib, json; S = importlib.import_module('🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🧍️staffage.🐍️'); print(json.dumps([str(S._SOURCES), str(S._EXPORTER)]))"


def sources_in_a_fresh_process(snapshot: Path | None) -> list[str]:
    environment = {key: value for key, value in os.environ.items() if key != CASE["variable"]}
    if snapshot is not None:
        environment[CASE["variable"]] = str(snapshot)
    process = subprocess.run([sys.executable, "-c", PROBE], capture_output=True, text=True, check=True, timeout=300,
                             env={**environment, "PYTHONPATH": os.pathsep.join(sys.path)})
    return json.loads(process.stdout.strip().splitlines()[-1])


class SnapshotTest(unittest.TestCase):
    def test_live_tree_is_the_default(self):
        sources, exporter = sources_in_a_fresh_process(None)
        self.assertEqual(Path(sources), S._WORKSPACE / "🎓️teaching/🏛️architecture/🧍️staffage")
        self.assertEqual(Path(exporter), Path(sources) / CASE["exporterRelative"])

    def test_the_variable_moves_sources_and_exporter_to_the_snapshot(self):
        with tempfile.TemporaryDirectory() as root:
            snapshot = Path(root) / CASE["snapshot"]
            snapshot.mkdir()
            sources, exporter = sources_in_a_fresh_process(snapshot)
            self.assertEqual(Path(sources), snapshot.resolve())
            self.assertEqual(Path(exporter), snapshot.resolve() / CASE["exporterRelative"])

    def test_imports_that_leave_the_snapshot_follow_the_framework_link_to_the_real_files(self):
        with tempfile.TemporaryDirectory() as root:
            real = Path(root).resolve() / "real-framework"
            real.mkdir()
            (real / "mod.ts").write_text("export const x = 1;\n", encoding="utf-8")
            workspace = Path(root).resolve() / "ws"
            (workspace / "🎓️teaching/🏛️architecture/🧍️staffage" / Path(CASE["exporterRelative"]).parent).mkdir(parents=True)
            (workspace / "🧰️framework").symlink_to(real)
            snapshot = workspace / "🎓️teaching/🏛️architecture/🧍️staffage"
            (snapshot / CASE["exporterRelative"]).write_text('import { x } from "../../../../../../🧰️framework/mod.ts";\n', encoding="utf-8")
            self.assertEqual(S._imports(snapshot), {snapshot / CASE["exporterRelative"], real / "mod.ts"})

    def test_a_missing_snapshot_is_loud(self):
        with tempfile.TemporaryDirectory() as root:
            with self.assertRaises(subprocess.CalledProcessError):
                sources_in_a_fresh_process(Path(root) / "absent")


if __name__ == "__main__":
    unittest.main()

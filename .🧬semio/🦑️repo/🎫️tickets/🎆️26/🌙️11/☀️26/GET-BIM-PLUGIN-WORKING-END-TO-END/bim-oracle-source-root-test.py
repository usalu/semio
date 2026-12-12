"""🧪 Ensure independent format oracles use the acceptance source root."""
import os
import runpy
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

HERE = Path(__file__).parent
RELATIVE = Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any")

class SourceRootTest(unittest.TestCase):
    def test_isolated_and_combined_oracles_use_the_selected_source(self):
        generated = HERE / "🗑️generated"
        generated.mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=generated) as directory:
            root = Path(directory).resolve()
            with patch.dict(os.environ, {"BIM_SOURCE_ROOT": str(root)}):
                isolated = runpy.run_path(str(HERE / "bim-house-single-format-oracle.py"))
                self.assertEqual(isolated["ROOT"], root / RELATIVE)
                with self.assertRaises(FileNotFoundError) as failed:
                    runpy.run_path(str(HERE / "bim-world-format-oracle.py"))
                self.assertEqual(Path(failed.exception.filename), root / RELATIVE / "🧪️tests/🌿️export-bim-1-gbxml/🐍️.py")

    def test_unset_uses_workspace_and_relative_root_is_refused(self):
        with patch.dict(os.environ, {}, clear=True):
            isolated = runpy.run_path(str(HERE / "bim-house-single-format-oracle.py"))
            self.assertEqual(isolated["ROOT"], Path.cwd() / RELATIVE)
        with patch.dict(os.environ, {"BIM_SOURCE_ROOT": "relative"}):
            with self.assertRaises(ValueError):
                runpy.run_path(str(HERE / "bim-house-single-format-oracle.py"))

if __name__ == "__main__":
    unittest.main()

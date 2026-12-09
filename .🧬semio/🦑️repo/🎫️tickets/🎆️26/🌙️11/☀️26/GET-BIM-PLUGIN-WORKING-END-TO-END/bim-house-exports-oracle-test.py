"""🧪 Exercise the House export reader against committed artifacts and invalid input."""

import importlib.util
import io
import unittest
from pathlib import Path

HERE = Path(__file__).parent
ROOT = Path.cwd()
FIXTURES = ROOT / "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures"
spec = importlib.util.spec_from_file_location("house_oracle", HERE / "bim-house-exports-oracle.py")
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)


class ExportOracleTest(unittest.TestCase):
    def test_committed_bcf_and_pdf(self):
        self.assertEqual(len(oracle.inspect_bcf(FIXTURES / "🚪️bcf/🏢️frame/issues.bcf")), 3)
        self.assertGreater(len(oracle.inspect_pdf(FIXTURES / "🚪️sheets/🏠️room/sheets.pdf")), 0)

    def test_corrupt_inputs_refused(self):
        with self.assertRaises(Exception):
            oracle.inspect_bcf(io.BytesIO(b"not zip"))
        with self.assertRaises(Exception):
            oracle.inspect_pdf(io.BytesIO(b"not pdf"))


if __name__ == "__main__":
    unittest.main()

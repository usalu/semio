import json
from pathlib import Path
import unittest

HERE = Path(__file__).parent


def launch(row):
    if not row["custody"] or not row["configured"]:
        return None, 2
    label = "unit-growth:" + row["grant"]
    return label, row["childExit"] if row["started"] else 2


class GrowthParentVectors(unittest.TestCase):
    def test_contract(self):
        for row in json.loads((HERE / "native-cargo-growth-parent-vectors.json").read_text())["vectors"]:
            with self.subTest(row=row):
                self.assertEqual(launch(row), (row["label"], row["result"]))

    def test_staged_order_and_result(self):
        patch = (HERE / "native-cargo-growth-parent.patch").read_text()
        self.assertLess(patch.index("let jobs = self.prepare"), patch.index("configure(&mut command,jobs)"))
        self.assertLess(patch.index("self.checked()?;"), patch.index("start().map_err"))
        self.assertIn("scope.run_configured_with_start(command", patch)
        self.assertIn("Some(Ok(code))=>Ok(code)", patch)


if __name__ == "__main__":
    unittest.main()

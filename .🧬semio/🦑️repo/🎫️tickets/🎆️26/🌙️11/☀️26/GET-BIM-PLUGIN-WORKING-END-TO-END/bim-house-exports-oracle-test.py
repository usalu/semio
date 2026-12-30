"""🧪 Exercise the House export reader against committed artifacts and invalid input."""

import hashlib
import importlib.util
import io
import json
import runpy
import sys
import tempfile
import unittest
import zipfile
from contextlib import redirect_stdout
from unittest.mock import patch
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


    def test_paired_viewpoints_are_unique_ifc_roots(self):
        import ifcopenshell

        model = ifcopenshell.file(schema="IFC4")
        selected = "0AAAAAAAAAAAAAAAAAAAAA"
        isolated = "0BBBBBBBBBBBBBBBBBBBBB"
        model.create_entity("IfcWall", GlobalId=selected)
        model.create_entity("IfcStair", GlobalId=isolated)

        def bcf(selection, exception):
            output = io.BytesIO()
            with zipfile.ZipFile(output, "w") as archive:
                archive.writestr("bcf.version", '<Version VersionId="2.1"/>')
                archive.writestr("one/markup.bcf", '<Markup><Topic Guid="one"><Title>Stair</Title></Topic></Markup>')
                archive.writestr("one/view.bcfv", f'<VisualizationInfo><Components><Selection><Component IfcGuid="{selection}"/></Selection><Visibility><Exceptions><Component IfcGuid="{exception}"/></Exceptions></Visibility></Components></VisualizationInfo>')
            return output

        self.assertEqual(oracle.inspect_bcf(bcf(selected, isolated), ifc_model=model), ["Stair"])
        script = HERE / "bim-house-paired-oracle.py"
        generated = HERE / "🗑️generated"
        generated.mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=generated) as temporary:
            ifc_path, bcf_path = Path(temporary) / "Family-House.ifc", Path(temporary) / "Family-House.bcfzip"
            model.write(str(ifc_path))
            bcf_path.write_bytes(bcf(selected, isolated).getvalue())
            output = io.StringIO()
            with patch.object(sys, "argv", [str(script), str(bcf_path), str(ifc_path)]), redirect_stdout(output):
                runpy.run_path(str(script), run_name="__main__")
            report = json.loads(output.getvalue())
            self.assertEqual(report, {
                "pairedHouseIssues": ["Stair"],
                "artifactSha256": {
                    "bcf": hashlib.sha256(bcf_path.read_bytes()).hexdigest(),
                    "ifc": hashlib.sha256(ifc_path.read_bytes()).hexdigest(),
                },
            })
        with self.assertRaisesRegex(ValueError, "occurs 0 times"):
            oracle.inspect_bcf(bcf(selected, "0CCCCCCCCCCCCCCCCCCCCC"), ifc_model=model)
        model.create_entity("IfcWall", GlobalId=selected)
        with self.assertRaisesRegex(ValueError, "occurs 2 times"):
            oracle.inspect_bcf(bcf(selected, isolated), ifc_model=model)


if __name__ == "__main__":
    unittest.main()

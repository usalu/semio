from pathlib import Path
from zipfile import ZipFile
from openpyxl.xml.functions import fromstring
import openpyxl

root = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets")
cases = [(root / "🔒️strict/🧪️tests/🧫️fixtures/🔒️reuse-marketplaces-strict.xlsx", "http://purl.oclc.org/ooxml/spreadsheetml/main"), (root / "🧱️base/🧪️tests/🧫️fixtures/📏️large-grid/📦️package.xlsx", "http://schemas.openxmlformats.org/spreadsheetml/2006/main")]
for path, namespace in cases:
    with ZipFile(path) as archive:
        worksheets = [name for name in archive.namelist() if name.startswith("xl/worksheets/") and name.endswith(".xml")]
        assert worksheets
        for name in worksheets:
            assert fromstring(archive.read(name)).tag == "{" + namespace + "}worksheet", (path, name)
transitional = openpyxl.load_workbook(cases[1][0], read_only=True, data_only=True)
assert transitional.sheetnames
print("Strict and Transitional worksheet namespaces: OpenPyXL XML parser passed; Transitional OpenPyXL reopen passed")

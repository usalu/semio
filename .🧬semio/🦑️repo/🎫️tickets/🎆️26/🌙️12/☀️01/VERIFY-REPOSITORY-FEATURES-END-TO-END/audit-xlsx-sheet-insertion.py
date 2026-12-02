"""➕ Verify an independently generated insertion-result workbook."""

import io
import json
import sys
from pathlib import Path

root = Path(__file__).parent
sys.path.insert(0, str(root / "🗑️generated" / "openpyxl"))
sys.path.insert(0, str(root / "🗑️generated" / "calamine"))
sys.path.extend(str(p) for p in (Path.home() / ".cache/uv/archive-v0").glob("*") if (p / "xlsxwriter/__init__.py").is_file())
import openpyxl
import xlsxwriter
from python_calamine import CalamineWorkbook

fixture = json.loads(Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/➕sheet-insertion/🔣️.json").read_text())
output = io.BytesIO()
book = xlsxwriter.Workbook(output, {"in_memory": True})
book.add_worksheet(fixture["inserted"])
old = book.add_worksheet(fixture["existing"])
old.write_formula("A1", "=" + fixture["reference"], None, fixture["afterCached"])
book.close()
data = output.getvalue()
loaded = openpyxl.load_workbook(io.BytesIO(data), data_only=False)
assert loaded.sheetnames == [fixture["inserted"], fixture["existing"]]
assert loaded[fixture["existing"]]["A1"].value == "=" + fixture["reference"]
assert CalamineWorkbook.from_filelike(io.BytesIO(data)).get_sheet_by_name(fixture["existing"]).to_python()[0][0] == fixture["afterCached"]
print("xlsxwriter formula; openpyxl reference; calamine cached value agree")

"""🧮 Verify worksheet SUBTOTAL cases against LibreOffice's XLSX caches."""
from math import isclose
from pathlib import Path
from subprocess import run
from tempfile import TemporaryDirectory
import json

from openpyxl import Workbook, load_workbook
from openpyxl.worksheet.filters import AutoFilter
from openpyxl.worksheet.table import Table, TableColumn


def main():
    ticket = Path(__file__).resolve().parent
    source_fixture = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧮️calculation/📈️statistics/subtotal-ranges-fixture.json")
    fixture = json.loads(source_fixture.read_text(encoding="utf-8"))
    workbook = Workbook()
    results = workbook.active
    results.title = "Results"
    for name, metadata in fixture["sheets"].items():
        sheet = workbook.create_sheet(name)
        for row, value in enumerate(fixture["rows"], 1):
            sheet.cell(row, 1, value)
        for row in metadata.get("hiddenRows", []):
            sheet.row_dimensions[row].hidden = True
        if table := metadata.get("table"):
            reference = table if isinstance(table, str) else table["range"]
            args = {}
            if isinstance(table, dict):
                auto = AutoFilter(ref=reference)
                auto.add_filter_column(0, table["allowed"])
                args = {"autoFilter": auto, "tableColumns": [TableColumn(id=1, name="Quantity")]}
                sheet.sheet_properties.filterMode = True
            sheet.add_table(Table(displayName=f"{name}Table", ref=reference, **args))
        if filters := metadata.get("filter"):
            sheet.auto_filter.ref = filters["range"]
            if not filters.get("controlsOnly"):
                sheet.sheet_properties.filterMode = True
                sheet.auto_filter.add_filter_column(0, filters["allowed"])
    for row, case in enumerate(fixture["cases"], 1):
        results.cell(row, 1, f'={case["formula"]}')
    generated = ticket / "🗑️generated"
    generated.mkdir(exist_ok=True)
    with TemporaryDirectory(prefix="sub-", dir=generated) as work:
        root = Path(work)
        source = root / "subtotal.xlsx"
        output = root / "result"
        output.mkdir()
        workbook.save(source)
        profile = (root / "profile").as_uri()
        run(["soffice", "--headless", f"-env:UserInstallation={profile}", "--convert-to", "xlsx:Calc MS Excel 2007 XML", "--outdir", str(output), str(source)], check=True)
        cached = load_workbook(output / source.name, data_only=True)
        mismatches = []
        for row, case in enumerate(fixture["cases"], 1):
            value = cached["Results"].cell(row, 1).value
            expected = case["expected"]
            print(case["formula"], value)
            equal = isclose(value, expected) if isinstance(value, (int, float)) and isinstance(expected, (int, float)) else value == expected
            if not equal:
                mismatches.append((case, value))
        assert not mismatches, mismatches
    print(f'LibreOffice matched {len(fixture["cases"])} SUBTOTAL cases')


if __name__ == "__main__":
    main()

import json
from pathlib import Path
import sqlite3
import subprocess
import sys

from openpyxl import Workbook, load_workbook


def main():
    """✖️ Checks the neutral SUMPRODUCT formulas with LibreOffice."""
    fixture = json.loads(Path(sys.argv[1]).read_text())
    root = Path(__file__).parent / "🗑️generated" / "sumproduct"
    root.mkdir(parents=True, exist_ok=True)
    output = root / "calc"
    output.mkdir(exist_ok=True)
    book = Workbook()
    result = book.active
    result.title = "Summary"
    for name, cells in fixture["sheets"].items():
        sheet = book.create_sheet(name)
        for address, value in cells.items():
            sheet[address] = value["error"] if isinstance(value, dict) else value
    for row, case in enumerate(fixture["cases"], 1):
        result.cell(row, 1, "=" + case["formula"])
    input_path = root / "sumproduct.xlsx"
    book.save(input_path)
    subprocess.run(
        ["soffice", "-env:UserInstallation=" + (root / "profile").resolve().as_uri(),
         "--headless", "--convert-to", "xlsx", "--outdir", str(output), str(input_path)],
        check=True,
    )
    sheet = load_workbook(output / input_path.name, data_only=True)["Summary"]
    failures = []
    for row, case in enumerate(fixture["cases"], 1):
        actual = sheet.cell(row, 1).value
        expected = case.get("libreOfficeExpected", case["expected"])
        expected = expected["error"] if isinstance(expected, dict) else expected
        print(case["name"], actual)
        if expected != actual:
            failures.append((case["name"], expected, actual))
    assert not failures, failures

    expected = {case["name"]: case["expected"] for case in fixture["cases"]}
    sales = json.dumps(fixture["sheets"]["Sales"])
    with sqlite3.connect(":memory:") as database:
        product = database.execute("""
            SELECT sum(CASE WHEN a.type IN ('integer','real') AND b.type IN ('integer','real')
                            THEN a.atom * b.atom ELSE 0 END)
            FROM json_each(?1) AS a JOIN json_each(?1) AS b ON substr(a.key,2)=substr(b.key,2)
            WHERE a.key LIKE 'A_' AND b.key LIKE 'B_'
        """, (sales,)).fetchone()[0]
        single = database.execute("""
            SELECT sum(CASE WHEN type IN ('integer','real') THEN atom ELSE 0 END)
            FROM json_each(?1) WHERE key LIKE 'A_'
        """, (sales,)).fetchone()[0]
    assert [product, product, single] == [expected[name] for name in ("nonnumeric", "whole-column", "single-argument")]
    print("SQLite matches the Excel numeric-only results")


if __name__ == "__main__":
    main()

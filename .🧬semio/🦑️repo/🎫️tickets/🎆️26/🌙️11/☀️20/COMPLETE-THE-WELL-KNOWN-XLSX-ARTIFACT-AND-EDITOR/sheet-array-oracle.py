import json
from pathlib import Path
import subprocess
import sys

from openpyxl import Workbook, load_workbook
from openpyxl.worksheet.formula import ArrayFormula


def main():
    """📐️ Checks the pre- and post-sheet-edit array caches with LibreOffice."""
    fixture = json.loads(Path(sys.argv[1]).read_text())["sheetEdits"]
    work = Path(__file__).parent / "🗑️generated" / "sheet-array-oracle"
    source, output = work / "in", work / "out"
    source.mkdir(parents=True, exist_ok=True)
    output.mkdir(parents=True, exist_ok=True)
    paths = []
    for case in fixture["cases"]:
        kind = case["kind"]
        book = Workbook()
        result = book.active
        result.title = "Result"
        if kind != "remove":
            data = book.create_sheet("Changed" if kind == "rename" else "Input", 1 if kind == "move" else 0)
            for row, value in enumerate(fixture["inputs"], 1):
                data.cell(row, 1, value)
        formula = case["formula"] if kind != "remove" else 'INDIRECT("Input!A1:A2")*2'
        result["B2"] = ArrayFormula(fixture["range"], "=" + formula)
        result["C2"] = "=" + fixture["dependentFormula"]
        path = source / f"{kind}.xlsx"
        book.save(path)
        paths.append(path)
    subprocess.run(
        ["soffice", "-env:UserInstallation=" + (work / "profile").resolve().as_uri(),
         "--headless", "--convert-to", "xlsx", "--outdir", str(output), *map(str, paths)],
        check=True,
    )
    for case, path in zip(fixture["cases"], paths):
        sheet = load_workbook(output / path.name, data_only=True)["Result"]
        actual = [sheet[cell].value for cell in ("B2", "B3", "C2")]
        assert actual == case["cache"], (case["kind"], actual)
        print(case["kind"], actual)


if __name__ == "__main__":
    main()

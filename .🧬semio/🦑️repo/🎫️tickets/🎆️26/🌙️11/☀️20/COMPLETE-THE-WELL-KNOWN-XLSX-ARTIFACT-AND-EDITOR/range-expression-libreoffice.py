"""🧮 Verify the numeric range-expression fixture with LibreOffice."""
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
from openpyxl import Workbook, load_workbook
from openpyxl.worksheet.formula import ArrayFormula

ticket = Path(__file__).resolve().parent
workspace = next(parent for parent in ticket.parents if (parent / "✏️s").is_dir())
fixture = next((workspace / "✏️s").rglob("📊️mounted-workbook/🔣️.json"))
case = json.loads(fixture.read_text())
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="range-expression-", dir=generated) as work:
    directory = Path(work)
    output = directory / "out"
    output.mkdir()
    source = directory / "source.xlsx"
    book = Workbook()
    sheet = book.active
    for row, value in enumerate(case["sourceValues"], 2):
        sheet[f"A{row}"] = value
    sheet["B2"] = ArrayFormula(case["range"], case["cancelRetryFormula"])
    sheet["C2"] = ArrayFormula("C2:C4", "=A4:A2/2")
    sparse_case = case["sparseRange"]
    sparse = book.create_sheet("Sparse")
    for row, col, value in sparse_case["source"]:
        sparse.cell(row, col + 1, value)
    destination = sparse_case["destination"]
    sparse[destination.split(":")[0]] = ArrayFormula(destination, sparse_case["formula"])
    book.save(source)
    book.close()
    subprocess.run(["soffice", "-env:UserInstallation=" + (directory / "profile").as_uri(), "--headless", "--convert-to", "xlsx", "--outdir", str(output), str(source)], check=True, stdout=subprocess.DEVNULL)
    actual = load_workbook(output / source.name, data_only=True)
    values = [actual.active[f"B{row}"].value for row in range(2, 5)]
    reversed_values = [actual.active[f"C{row}"].value for row in range(2, 5)]
    sparse_values = [cell.value for row in actual["Sparse"][destination] for cell in row]
    actual.close()
    assert sparse_values == sparse_case["expectedCachedValues"], sparse_values
    assert reversed_values == [1, 1.5, 2], reversed_values
    assert values == case["expectedCachedValues"], values
print("LibreOffice matches the mounted range-expression cache")

"""🔢 Inspect LibreOffice multi-cell scalar-reference array behavior."""
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
from openpyxl import Workbook, load_workbook
from openpyxl.worksheet.formula import ArrayFormula

ticket = Path(__file__).resolve().parent
workspace = next(parent for parent in ticket.parents if (parent / "✏️s").is_dir())
fixture = next((workspace / "✏️s").rglob("🧮️array-evaluation/repeated-reference.json"))
case = json.loads(fixture.read_text())
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="repeated-reference-", dir=generated) as work:
    directory = Path(work)
    output = directory / "out"
    output.mkdir()
    source = directory / "source.xlsx"
    book = Workbook()
    book.active.title = case["sheet"]
    for address, value in case["input"].items():
        book.active[address] = value
    book.active["B2"] = ArrayFormula(case["destination"], case["formula"])
    book.save(source)
    book.close()
    subprocess.run(["soffice", "-env:UserInstallation=" + (directory / "profile").as_uri(), "--headless", "--convert-to", "xlsx", "--outdir", str(output), str(source)], check=True, stdout=subprocess.DEVNULL)
    actual = load_workbook(output / source.name, data_only=True)
    values = [actual.active[f"B{row}"].value for row in range(2, 5)]
    actual.close()
    assert values == case["expected"], values
    print("LibreOffice matches the repeated reference array cache")

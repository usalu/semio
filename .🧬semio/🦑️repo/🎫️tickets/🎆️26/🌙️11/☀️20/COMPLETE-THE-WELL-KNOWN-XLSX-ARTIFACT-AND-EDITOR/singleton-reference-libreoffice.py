"""🔢 Verify the single-reference array cache against LibreOffice."""
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
from openpyxl import Workbook, load_workbook
from openpyxl.worksheet.formula import ArrayFormula

ticket = Path(__file__).resolve().parent
workspace = next(parent for parent in ticket.parents if (parent / "✏️s").is_dir())
fixture = next((workspace / "✏️s").rglob("🧮️array-evaluation/single-reference.json"))
case = json.loads(fixture.read_text())
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="singleton-reference-", dir=generated) as work:
    directory = Path(work)
    output = directory / "out"
    output.mkdir()
    source = directory / "source.xlsx"
    book = Workbook()
    sheet = book.active
    sheet.title = case["sheet"]
    for address, value in case["input"].items():
        sheet[address] = value
    sheet[case["destination"]] = ArrayFormula(case["destination"], case["formula"])
    book.save(source)
    book.close()
    subprocess.run(["soffice", "-env:UserInstallation=" + (directory / "profile").as_uri(), "--headless", "--convert-to", "xlsx", "--outdir", str(output), str(source)], check=True, stdout=subprocess.DEVNULL)
    actual = load_workbook(output / source.name, data_only=True)
    values = [actual[case["sheet"]][case["destination"]].value]
    actual.close()
    assert values == case["expected"], values
print("LibreOffice matches the singleton reference cache")

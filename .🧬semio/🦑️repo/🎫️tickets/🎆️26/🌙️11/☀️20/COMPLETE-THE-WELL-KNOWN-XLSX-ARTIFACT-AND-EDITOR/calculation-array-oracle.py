"""🔢 Compare the cached legacy array values with LibreOffice."""

import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from openpyxl import Workbook, load_workbook
from openpyxl.worksheet.formula import ArrayFormula

ticket = Path(__file__).resolve().parent
xlsx = ticket.parents[6] / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx"
fixture = next(xlsx.glob("**/📊️mounted-workbook/🔣️.json"))
case = json.loads(fixture.read_text(encoding="utf-8"))
clipboard_fixture = next(xlsx.glob("**/📋️clipboard/🧪️tests/🧫️fixtures/🔣️.json"))
clipboard = json.loads(clipboard_fixture.read_text(encoding="utf-8"))["arrayClipboard"]
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)

with TemporaryDirectory(prefix="scalar-array-", dir=generated) as work:
    directory = Path(work)
    output = directory / "out"
    output.mkdir()
    source = directory / "array.xlsx"
    book = Workbook()
    anchor = case["range"].split(":")[0]
    book.active[anchor] = ArrayFormula(case["range"], case["formula"])
    pasted = book.create_sheet("Clipboard")
    for row, text in enumerate(clipboard["text"].splitlines(), 2):
        pasted[f"A{row}"] = float(text.split("\t")[0])
    replacement_range = clipboard["replacementRange"]
    pasted[replacement_range.split(":")[0]] = ArrayFormula(replacement_range, "=" + clipboard["replacementFormula"])
    book.save(source)
    book.close()
    subprocess.run(
        ["soffice", "-env:UserInstallation=" + (directory / "profile").as_uri(),
         "--headless", "--convert-to", "xlsx", "--outdir", str(output), str(source)],
        check=True,
        stdout=subprocess.DEVNULL,
    )
    actual = load_workbook(output / source.name, data_only=True)
    values = [cell.value for row in actual.active[case["range"]] for cell in row]
    pasted_values = [cell.value for row in actual["Clipboard"][replacement_range] for cell in row]
    actual.close()
    assert values == case["constantCachedValues"], values
    assert pasted_values == clipboard["replacementCached"], pasted_values

print("LibreOffice matches the scalar and clipboard replacement array caches")

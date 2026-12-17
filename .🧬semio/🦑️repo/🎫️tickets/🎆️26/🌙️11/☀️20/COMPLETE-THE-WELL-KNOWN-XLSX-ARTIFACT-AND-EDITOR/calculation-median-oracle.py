"""🧮 Check XLSX median calculation vectors against LibreOffice."""

import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

import openpyxl

ticket = Path(__file__).resolve().parent
artifact = ticket.parents[6] / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx"
fixture = next(artifact.glob("**/🧮️formula-recalculation/📊️median.json"))
cases = json.loads(fixture.read_text(encoding="utf-8"))["cases"]
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
soffice = sys.argv[1] if len(sys.argv) > 1 else "soffice"

with TemporaryDirectory(prefix="median-", dir=generated) as work:
    directory = Path(work)
    output = directory / "out"
    output.mkdir()
    sources = []
    for case in cases:
        book = openpyxl.Workbook()
        book.remove(book.active)
        for sheet in case["sheets"]:
            worksheet = book.create_sheet(sheet["name"])
            for ref, value in sheet["cells"].items():
                worksheet[ref] = value
        source = directory / (case["id"] + ".xlsx")
        book.save(source)
        sources.append(source)

    subprocess.run(
        [soffice, "-env:UserInstallation=" + (directory / "profile").as_uri(),
         "--headless", "--convert-to", "xlsx", "--outdir", str(output), *map(str, sources)],
        check=True,
        stdout=subprocess.DEVNULL,
    )
    for case, source in zip(cases, sources, strict=True):
        actual = openpyxl.load_workbook(output / source.name, data_only=True)
        for address, expected in case["expected"].items():
            sheet, ref = address.rsplit("!", 1)
            value = actual[sheet][ref].value
            want = expected["error"] if isinstance(expected, dict) else expected
            if value != want:
                sys.exit(f'{case["id"]} {address}: {value!r} != {want!r}')
        actual.close()

print("LibreOffice matches all median vectors")

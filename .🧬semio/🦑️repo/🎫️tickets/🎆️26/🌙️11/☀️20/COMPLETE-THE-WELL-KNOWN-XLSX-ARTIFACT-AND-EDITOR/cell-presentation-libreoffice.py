import csv
import json
import subprocess
from pathlib import Path
from xml.sax.saxutils import escape
from zipfile import ZIP_DEFLATED, ZipFile


ticket = Path(__file__).resolve().parent
workspace = next(parent for parent in ticket.parents if (parent / "🧰️framework").is_dir())
fixtures = workspace / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🔢️number-format"
cases = json.loads((fixtures / "📊️cell-presentation.json").read_text())["cells"]
output = ticket / "🗑️generated/cell-presentation"
output.mkdir(parents=True, exist_ok=True)
namespace = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
for language, locale_id in (("en", "409"), ("de", "407")):
    directory = output / language
    directory.mkdir(exist_ok=True)
    source = directory / "presentation.xlsx"
    rows = []
    for row, case in enumerate(cases, 1):
        body = escape(case["input"])
        if case["kind"].startswith("formula-"):
            style = ' s="1"' if case["kind"] == "formula-number" else ""
            cell = f'<c r="A{row}"{style}><f>{body}</f></c>'
        else:
            cell = f'<c r="A{row}" t="inlineStr"><is><t>{body}</t></is></c>'
        rows.append(f'<row r="{row}">{cell}<c r="B{row}"><v>{row}</v></c></row>')
    part = f'<worksheet xmlns="{namespace}"><sheetData>{"".join(rows)}</sheetData></worksheet>'
    styles = (
        f'<styleSheet xmlns="{namespace}"><numFmts count="1"><numFmt numFmtId="164" formatCode="[$-{locale_id}]0.000"/></numFmts>'
        '<fonts count="1"><font/></fonts><fills count="1"><fill/></fills><borders count="1"><border/></borders>'
        '<cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs>'
        '<cellXfs count="2"><xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/>'
        '<xf numFmtId="164" fontId="0" fillId="0" borderId="0" xfId="0" applyNumberFormat="1"/></cellXfs></styleSheet>'
    )
    replacements = {"xl/worksheets/sheet1.xml": part.encode(), "xl/styles.xml": styles.encode()}
    with ZipFile(fixtures / "openpyxl.xlsx") as original, ZipFile(source, "w", ZIP_DEFLATED) as workbook:
        for name in original.namelist():
            workbook.writestr(name, replacements[name] if name in replacements else original.read(name))
    subprocess.run(
        ["soffice", "-env:UserInstallation=" + (directory / "profile").as_uri(), "--headless", "--convert-to",
         "csv:Text - txt - csv (StarCalc):44,34,76,1,,0,false,true,true,false,false,-1",
         "--outdir", str(directory), str(source)],
        check=True,
    )
    with (directory / "presentation-Sheet.csv").open(encoding="utf-8-sig", newline="") as stream:
        actual = [record[0] for record in csv.reader(stream)]
    expected = [case[language] for case in cases]
    assert actual == expected, (language, actual, expected)
    print(language, actual)

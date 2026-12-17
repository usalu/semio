import csv
import json
import subprocess
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile


ticket = Path(__file__).resolve().parent
workspace = next(parent for parent in ticket.parents if (parent / "🧰️framework").is_dir())
fixtures = workspace / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🔢️number-format"
cases = json.loads((fixtures / "🕰️time-display.json").read_text())["cells"]
output = ticket / "🗑️generated/time-display"
output.mkdir(parents=True, exist_ok=True)
source = output / "time-display.xlsx"
namespace = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
rows = "".join(f'<row r="{row}"><c r="A{row}" s="{row}"><v>{case["value"]}</v></c></row>' for row, case in enumerate(cases, 1))
part = f'<worksheet xmlns="{namespace}"><sheetData>{rows}</sheetData></worksheet>'
codes = {20: "h:mm", 21: "h:mm:ss", 45: "mm:ss", 46: "[h]:mm:ss"}
formats = "".join(f'<numFmt numFmtId="{format_id + 164}" formatCode="[$-409]{code}"/>' for format_id, code in codes.items())
xfs = '<xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/>' + "".join(
    f'<xf numFmtId="{case["format"] + 164}" fontId="0" fillId="0" borderId="0" xfId="0" applyNumberFormat="1"/>' for case in cases
)
styles = (
    f'<styleSheet xmlns="{namespace}"><numFmts count="{len(codes)}">{formats}</numFmts><fonts count="1"><font/></fonts><fills count="1"><fill/></fills>'
    '<borders count="1"><border/></borders><cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs>'
    f'<cellXfs count="{len(cases) + 1}">{xfs}</cellXfs></styleSheet>'
)
replacements = {"xl/worksheets/sheet1.xml": part.encode(), "xl/styles.xml": styles.encode()}
with ZipFile(fixtures / "openpyxl.xlsx") as original, ZipFile(source, "w", ZIP_DEFLATED) as workbook:
    for name in original.namelist():
        workbook.writestr(name, replacements[name] if name in replacements else original.read(name))
subprocess.run(
    ["soffice", "-env:UserInstallation=" + (output / "profile").as_uri(), "--headless", "--convert-to",
     "csv:Text - txt - csv (StarCalc):44,34,76,1,,0,false,true,true,false,false,-1",
     "--outdir", str(output), str(source)],
    check=True,
)
with (output / "time-display-Sheet.csv").open(encoding="utf-8-sig", newline="") as stream:
    actual = [record[0] for record in csv.reader(stream)]
expected = [case["display"] for case in cases]
assert actual == expected, (actual, expected)
print(actual)

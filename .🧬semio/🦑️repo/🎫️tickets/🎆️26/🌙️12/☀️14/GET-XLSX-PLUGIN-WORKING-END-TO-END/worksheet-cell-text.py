"""Build the neutral SpreadsheetML cases and read their values with openpyxl."""
from io import BytesIO
from json import loads
from pathlib import Path
from sys import argv
from zipfile import ZipFile

from openpyxl import Workbook, load_workbook

fixture = loads(Path(argv[1]).read_text(encoding="utf-8"))
seed = BytesIO()
Workbook().save(seed)
namespace = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
relationship = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings"
rows = "".join(
    f'<row r="{row}"><c r="{case["address"]}" t="{case["type"]}">{case["body"]}</c></row>'
    for row, case in enumerate(fixture["worksheet"], 1)
)
worksheet = f'<worksheet xmlns="{namespace}"><sheetData>{rows}</sheetData></worksheet>'
table = f'<sst xmlns="{namespace}">{"".join(fixture["sharedStrings"])}</sst>'
package = BytesIO()
with ZipFile(seed) as original, ZipFile(package, "w") as archive:
    for name in original.namelist():
        contents = original.read(name)
        if name == "xl/worksheets/sheet1.xml":
            contents = worksheet.encode()
        elif name == "[Content_Types].xml":
            part = b'<Override PartName="/xl/sharedStrings.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml"/>'
            contents = contents.replace(b"</Types>", part + b"</Types>")
        elif name == "xl/_rels/workbook.xml.rels":
            arc = f'<Relationship Type="{relationship}" Id="rId3" Target="sharedStrings.xml"/>'
            contents = contents.replace(b"</Relationships>", arc.encode() + b"</Relationships>")
        archive.writestr(name, contents)
    archive.writestr("xl/sharedStrings.xml", table.encode())

workbook = load_workbook(package, data_only=True)
for case in fixture["worksheet"]:
    actual = workbook.active[case["address"]].value
    assert actual == case["value"], (case["address"], actual, case["value"])
print(f"openpyxl verified {len(fixture['worksheet'])} source-cell values")

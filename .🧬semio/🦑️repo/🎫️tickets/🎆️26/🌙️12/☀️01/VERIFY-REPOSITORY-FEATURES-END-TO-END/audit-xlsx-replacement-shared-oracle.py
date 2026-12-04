"""🧪 Independently frame a shared-string revision and cross-check its cell with OpenPyXL."""
from io import BytesIO
from pathlib import Path
from xml.dom import minidom
from zipfile import ZipFile
import xlsxwriter
from openpyxl import load_workbook

ticket = Path(__file__).parent
fixture = ticket / "audit-xlsx-numeric-inverse-revision.py"
env = {"__file__": str(fixture), "__name__": "independent_oracle"}
exec(compile(fixture.read_text().split("ticket=Path(__file__).parent")[0], str(fixture), "exec"), env)
workbook = BytesIO()
writer = xlsxwriter.Workbook(workbook, {"in_memory": True})
writer.add_worksheet("Sheet1").write("A1", "Hello")
writer.close()
workbook.seek(0)
assert load_workbook(workbook, read_only=True, data_only=True)["Sheet1"]["A1"].value == "Hello"
workbook.seek(0)
with ZipFile(workbook) as archive:
    strings = minidom.parseString(archive.read("xl/sharedStrings.xml"))
    entry = strings.getElementsByTagName("si")[0]
    assert entry.getElementsByTagName("t")[0].firstChild.data == "Hello"
    entry = minidom.parseString(entry.toxml()).documentElement
root = minidom.parseString('<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="1"><c r="A1" t="s"><v>0</v></c></row></sheetData></worksheet>').documentElement
value = int(env["revision"](root, [0, 0, 0]), 16)
for byte in env["subtree"](entry):
    value = ((value ^ byte) * 0x100000001b3) & ((1 << 64) - 1)
assert f"{value:016x}" == "0ef1740908331605"
print("OpenPyXL confirms authored shared string; independent XML framing yields 0ef1740908331605")

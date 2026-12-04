"""🧪 Read the neutral numeric reconstruction fixtures with OpenPyXL."""
from io import BytesIO
from pathlib import Path
from xml.dom import minidom
from zipfile import ZipFile
from openpyxl import Workbook, load_workbook
from openpyxl.styles import Font
import json

fixture = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base") / "🧬️schema/🧬️mutations/↩️retained-inverse/🧪️tests/🧫️fixtures/layout.json"
cases = json.loads(fixture.read_text())
namespace = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
seed = Workbook()
for index in range(1, 9):
    seed.active.cell(index, 1, index).font = Font(size=10 + index)
base = BytesIO()
seed.save(base)

def read_cell(xml):
    result = BytesIO()
    with ZipFile(base) as original, ZipFile(result, "w") as archive:
        for path in original.namelist():
            data = xml if path == "xl/worksheets/sheet1.xml" else original.read(path)
            archive.writestr(path, data)
    workbook = load_workbook(result, data_only=True)
    return workbook.active["A1"]

verified = 0
for case in cases:
    if not case["computedAccepts"]:
        continue
    root = minidom.parseString(
        f'<worksheet xmlns="{namespace}" xmlns:值="{namespace}"><sheetData><row>{case["original"]}</row></sheetData></worksheet>'
    )
    old = root.getElementsByTagNameNS(namespace, "c")[0]
    prior = read_cell(root.toxml(encoding="utf-8"))
    before = [(item.name, item.value) for item in old.attributes.values()]
    kept = [before[i] for i in case["attributes"]]
    if old.hasAttribute("t"):
        old.removeAttribute("t")
    assert kept == [(item.name, item.value) for item in old.attributes.values()]
    value_name = (old.prefix + ":" if old.prefix else "") + "v"
    assert len(value_name.encode()) - 1 == case["prefixBytes"]
    value = root.createElementNS(namespace, value_name)
    value.appendChild(root.createTextNode("9"))
    if old.firstChild:
        old.replaceChild(value, old.firstChild)
    else:
        old.appendChild(value)
    after = read_cell(root.toxml(encoding="utf-8"))
    assert prior.value == case["priorValue"] and after.value == 9
    assert isinstance(prior.value, bool) == isinstance(case["priorValue"], bool)
    assert prior.style_id == after.style_id == int(old.getAttribute("s") or 0)
    assert ("r" in dict(before)) == old.hasAttribute("r")
    verified += 1
assert verified == 5
print(f"OpenPyXL read all {verified} supported numeric replacements with the original coordinates and style")


direct = json.loads(fixture.with_name("direct.json").read_text())
for case in direct:
    def cell_from_fragment(fragment):
        return read_cell(f'<worksheet xmlns="{namespace}" xmlns:值="{namespace}"><sheetData><row>{fragment}</row></sheetData></worksheet>'.encode())
    before = cell_from_fragment(case["original"])
    after = cell_from_fragment(case["rebuilt"])
    assert before.value == case["before"] and after.value == case["value"]
    assert isinstance(before.value, bool) == isinstance(case["before"], bool)
    assert isinstance(after.value, bool) == isinstance(case["value"], bool)
    assert before.style_id == after.style_id == 7
print(f"OpenPyXL read all {len(direct)} Boolean and Empty edits with the expected types and style")

"""🧪 Round-trip inert and unsupported markup cases using openpyxl-produced OOXML."""
import json
from io import BytesIO
from pathlib import Path
from xml.etree import ElementTree as ET
from zipfile import ZIP_DEFLATED, ZipFile
from openpyxl import Workbook, load_workbook

ROOT = Path(__file__).resolve().parents[7]
CASES = ROOT / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/📘️workbook/validation-markup-cases.json"
SML = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
MC = "http://schemas.openxmlformats.org/markup-compatibility/2006"
XR = "http://schemas.microsoft.com/office/spreadsheetml/2014/revision"
X14AC = "http://schemas.microsoft.com/office/spreadsheetml/2009/9/ac"
X14 = "http://schemas.microsoft.com/office/spreadsheetml/2009/9/main"
for prefix, uri in [("", SML), ("mc", MC), ("xr", XR), ("x14", X14)]:
    ET.register_namespace(prefix, uri)

book = Workbook()
stream = BytesIO()
book.save(stream)
book.close()
for case in json.loads(CASES.read_text()):
    with ZipFile(BytesIO(stream.getvalue())) as original:
        files = {name: original.read(name) for name in original.namelist()}
    root = ET.fromstring(files["xl/worksheets/sheet1.xml"])
    root.set("xmlns:x14ac", X14AC)
    root.set(f"{{{MC}}}Ignorable", "missing" if case["child"] == "unbound" else "x14ac xr")
    root.set(f"{{{XR}}}uid", "{0}")
    if case["child"] == "extLst":
        ext = ET.SubElement(ET.SubElement(root, f"{{{SML}}}extLst"), f"{{{SML}}}ext", {"uri": "{example}"})
        ET.SubElement(ext, f"{{{X14}}}dataValidations")
    elif case["child"] == "alternate":
        ET.SubElement(root, f"{{{MC}}}AlternateContent")
    files["xl/worksheets/sheet1.xml"] = ET.tostring(root, encoding="utf-8", xml_declaration=True)
    namespaces = dict(value for event, value in ET.iterparse(BytesIO(files["xl/worksheets/sheet1.xml"]), events=["start-ns"]))
    parsed = ET.fromstring(files["xl/worksheets/sheet1.xml"])
    prefixes = parsed.get(f"{{{MC}}}Ignorable").split()
    unknown = any(prefix not in namespaces for prefix in prefixes)
    unknown |= any(child.tag in {f"{{{SML}}}extLst", f"{{{MC}}}AlternateContent"} for child in parsed)
    result = "indeterminate" if unknown else "not-applicable"
    assert result == case["expected"], case["id"]
    if case["child"] == "none":
        packed = BytesIO()
        with ZipFile(packed, "w", ZIP_DEFLATED) as archive:
            for name, value in files.items():
                archive.writestr(name, value)
        loaded = load_workbook(BytesIO(packed.getvalue()))
        assert loaded.active.data_validations.count == 0
        loaded.close()
print("openpyxl and independent XML markup custody passed: 4 cases")

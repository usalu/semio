"""📘 Verify independent OOXML sheet-removal metadata witnesses."""

import io
import json
import sys
from pathlib import Path
from xml.etree import ElementTree as ET
from zipfile import ZipFile

root = Path(__file__).parent
generated = root / "🗑️generated"
sys.path[:0] = [str(generated / library) for library in ("openpyxl", "calamine")]
sys.path.extend(str(p) for p in (Path.home() / ".cache/uv/archive-v0").glob("*") if (p / "xlsxwriter/__init__.py").is_file())
import openpyxl
import xlsxwriter
from python_calamine import CalamineWorkbook

fixture = json.loads(Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/➖sheet-metadata/🔣️.json").read_text())
transitional = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
strict = "http://purl.oclc.org/ooxml/spreadsheetml/main"
strict_namespaces = {
    transitional: strict,
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships": "http://purl.oclc.org/ooxml/officeDocument/relationships",
    "http://schemas.openxmlformats.org/officeDocument/2006/extended-properties": "http://purl.oclc.org/ooxml/officeDocument/extendedProperties",
    "http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes": "http://purl.oclc.org/ooxml/officeDocument/docPropsVTypes",
}


def strict_witness(data, output):
    """📗 Preserve the independently generated metadata in a Strict package."""
    ancillary = {"xl/styles.xml", "xl/theme/theme1.xml"}
    with ZipFile(io.BytesIO(data)) as source, ZipFile(output, "w") as archive:
        for info in source.infolist():
            if info.filename in ancillary:
                continue
            contents = source.read(info)
            if info.filename.startswith("xl/worksheets/"):
                assert ET.fromstring(contents).find(f".//{{{transitional}}}c") is None
            for old, new in strict_namespaces.items():
                contents = contents.replace(old.encode(), new.encode())
            if info.filename == "xl/workbook.xml":
                contents = contents.replace(b"<workbook ", b'<workbook conformance="strict" ', 1)
            if info.filename in ("[Content_Types].xml", "xl/_rels/workbook.xml.rels"):
                table = ET.fromstring(contents)
                for entry in list(table):
                    part = entry.get("PartName") or entry.get("Target")
                    if part is not None and (part.lstrip("/") in ancillary or f"xl/{part}" in ancillary):
                        table.remove(entry)
                contents = ET.tostring(table, encoding="utf-8", xml_declaration=True)
            archive.writestr(info, contents)


def verify_xml(data, spreadsheet_namespace, case):
    """🔎 Inspect scoped formulas and the workbook view without relying on reader normalization."""
    ns = {"s": spreadsheet_namespace}
    with ZipFile(io.BytesIO(data)) as archive:
        xml = ET.fromstring(archive.read("xl/workbook.xml"))
    assert [item.attrib["name"] for item in xml.findall("s:sheets/s:sheet", ns)] == case["remaining"]
    names = {node.attrib["name"]: (int(node.attrib["localSheetId"]) if "localSheetId" in node.attrib else None, node.text) for node in xml.findall("s:definedNames/s:definedName", ns)}
    assert names == {
        name["name"]: (case["expectedScopes"].get(name["name"]), name["formula"])
        for name in fixture["names"] if name["scope"] is None or name["name"] in case["expectedScopes"]
    }, (case["id"], names)
    view = xml.find("s:bookViews/s:workbookView", ns)
    assert int(view.attrib.get("activeTab", "0")) == case["expectedActive"]
    assert int(view.attrib.get("firstSheet", "0")) == case["expectedFirst"], (case["id"], view.attrib)


for case in fixture["cases"]:
    output = io.BytesIO()
    workbook = xlsxwriter.Workbook(output, {"in_memory": True})
    sheets = [workbook.add_worksheet(name) for name in case["remaining"]]
    sheets[case["expectedActive"]].activate()
    sheets[case["expectedFirst"]].set_first_sheet()
    workbook.define_name("GlobalRate", "=42")
    for name in fixture["names"]:
        if name["name"] in case["expectedScopes"]:
            index = case["expectedScopes"][name["name"]]
            workbook.define_name("'" + case["remaining"][index] + "'!" + name["name"], "=" + name["formula"])
    workbook.close()
    loaded = openpyxl.load_workbook(io.BytesIO(output.getvalue()), data_only=False)
    loaded.views[0].firstSheet = case["expectedFirst"]
    normalized = io.BytesIO()
    loaded.save(normalized)
    data = normalized.getvalue()
    verify_xml(data, transitional, case)
    loaded = openpyxl.load_workbook(io.BytesIO(data), data_only=False)
    assert loaded.sheetnames == case["remaining"]
    assert loaded.defined_names["GlobalRate"].attr_text == "42"
    for name, index in case["expectedScopes"].items():
        assert name in loaded[case["remaining"][index]].defined_names
    target = generated / f"sheet-metadata-strict-{case['id']}.xlsx"
    strict_witness(data, target)
    verify_xml(target.read_bytes(), strict, case)
    assert CalamineWorkbook.from_path(str(target)).sheet_names == case["remaining"]
    print(case["id"], "Transitional with OpenPyXL, Strict with Calamine, metadata matched in both")

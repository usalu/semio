"""🔬 Compare schema-legal padding encodings on an actual saved XLSX worksheet."""

from io import BytesIO
from pathlib import Path
import subprocess
import sys
import xml.etree.ElementTree as ET
from zipfile import ZipFile

generated = Path(__file__).resolve().parent / "🗑️generated"
sys.path[:0] = [str(generated / name) for name in ("calamine", "openpyxl")]
from openpyxl import load_workbook
from python_calamine import CalamineWorkbook

source, profile = Path(sys.argv[1]), sys.argv[2]
schema = generated / "xsd" / ("transitional" if profile == "transitional" else "") / "sml.xsd"
name = "xl/worksheets/sheet1.xml"
original = b'<t xml:space="preserve">  _x005F_x000D_  </t>'
samples = {
    "xml-space": original,
    "literal": b"<t>  _x005F_x000D_  </t>",
    "numeric-references": b"<t>&#32;&#32;_x005F_x000D_&#32;&#32;</t>",
    "cdata": b"<t><![CDATA[  _x005F_x000D_  ]]></t>",
}
with ZipFile(source) as incoming:
    worksheet = incoming.read(name)
    assert worksheet.count(original) == 1
    for label, sample in samples.items():
        updated = worksheet.replace(original, sample, 1)
        result = subprocess.run(["xmllint", "--nonet", "--noout", "--schema", str(schema), "-"], input=updated, capture_output=True)
        assert (result.returncode == 0) == (label != "xml-space")
        tree = ET.fromstring(updated)
        assert tree.find(".//{*}c[@r='A1']/{*}is/{*}t").text == "  _x005F_x000D_  "
        package = BytesIO()
        with ZipFile(package, "w") as outgoing:
            for part in incoming.namelist():
                outgoing.writestr(part, updated if part == name else incoming.read(part))
        book = CalamineWorkbook.from_filelike(BytesIO(package.getvalue()))
        seen = book.get_sheet_by_index(0).to_python(skip_empty_area=False)[0][0]
        expected_seen = "  _x000D_  " if label == "xml-space" else "_x000D_"
        assert seen == expected_seen, (label, seen)
        if profile == "transitional":
            excel = load_workbook(BytesIO(package.getvalue()))
            try:
                text = excel.active["A1"].value
                assert text == "  _x005F_x000D_  ", (label, text)
                print(label, "OpenPyXL", repr(text))

            finally:
                excel.close()
        print(label, "schema", "valid" if not result.returncode else "invalid", "Calamine", repr(seen))

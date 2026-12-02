"""🧪 Verify padded inline and shared text with the two official ECMA-376 spreadsheet schemas."""
from pathlib import Path
from subprocess import run
from xml.etree import ElementTree as ET
from zipfile import ZipFile

root = Path(__file__).parent / "🗑️generated"
profiles = (
    ("strict", "http://purl.oclc.org/ooxml/spreadsheetml/main", root / "xsd" / "sml.xsd"),
    ("transitional", "http://schemas.openxmlformats.org/spreadsheetml/2006/main", root / "xsd" / "transitional" / "sml.xsd"),
)
parts = (
    ("xl/worksheets/sheet1.xml", ".//s:c[@r='B1']/s:is/s:t", "  Behalten  "),
    ("xl/sharedStrings.xml", "s:si/s:t", "  Pool  "),
)
for profile, uri, schema in profiles:
    with ZipFile(root / f"schema-{profile}-pool.xlsx") as package:
        for path, target, expected in parts:
            original = package.read(path)
            valid = run(["xmllint", "--nonet", "--noout", "--schema", str(schema), "-"], input=original, capture_output=True)
            assert valid.returncode == 0, valid.stderr.decode()
            document = ET.fromstring(original)
            text = document.find(target, {"s": uri})
            assert text is not None and text.text == expected

            text.set("{http://www.w3.org/XML/1998/namespace}space", "preserve")
            incorrect = ET.tostring(document, encoding="utf-8")
            invalid = run(["xmllint", "--nonet", "--noout", "--schema", str(schema), "-"], input=incorrect, capture_output=True)
            assert invalid.returncode != 0 and b"attribute" in invalid.stderr and b"}space" in invalid.stderr, invalid.stderr.decode()
            print(f"{profile} {path}: padded text preserved, xml:space rejected")

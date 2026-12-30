"""Validate neutral source-format package fixtures independently."""
import json
from pathlib import Path
import xml.etree.ElementTree as ET
import jsonschema

root = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard")
schema = json.loads((root / "🧬️schema/format-package.json").read_text())
cases = json.loads((root / "🧪️tests/🧫️fixtures/format-package.json").read_text())
validator = jsonschema.Draft202012Validator(schema)
namespaces = {"http://schemas.openxmlformats.org/spreadsheetml/2006/main", "http://purl.oclc.org/ooxml/spreadsheetml/main"}

def semantic(value):
    rows = value["indices"]
    if not rows or not rows[0] or len(rows) * len(rows[0]) > 16384 or any(len(row) != len(rows[0]) for row in rows):
        return False
    flags = value["explicit"]
    if len(flags) != len(rows) or any(len(flag_row) != len(row) for flag_row, row in zip(flags, rows)):
        return False
    xml = value["styleSheet"]
    count = 1
    if xml is not None:
        try:
            root_node = ET.fromstring(xml)
            namespace, local = root_node.tag[1:].split("}", 1)
            if namespace not in namespaces or local != "styleSheet":
                return False
            tables = root_node.findall(f"{{{namespace}}}cellXfs")
            if len(tables) != 1:
                return False
            count = len(tables[0].findall(f"{{{namespace}}}xf"))
        except (ET.ParseError, ValueError):
            return False
    if value["theme"] is not None:
        try:
            theme = ET.fromstring(value["theme"])
        except ET.ParseError:
            return False
        if theme.tag not in {"{http://schemas.openxmlformats.org/drawingml/2006/main}theme", "{http://purl.oclc.org/ooxml/drawingml/main}theme"}:
            return False
    return count > 0 and all(index < count for row in rows for index in row)

for case in cases:
    valid = validator.is_valid(case["package"])
    assert valid == case["schemaAccepted"], case["id"]
    if valid:
        assert semantic(case["package"]) == case["accepted"], case["id"]
print(f"{len(cases)} source format schema and semantic cases passed")

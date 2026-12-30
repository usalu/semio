import argparse
import io
import json
from pathlib import Path
from zipfile import ZipFile

import jsonschema
from lxml import etree
from openpyxl import Workbook, load_workbook
from openpyxl.workbook.defined_name import DefinedName

parser = argparse.ArgumentParser()
parser.add_argument("fixture", type=Path)
parser.add_argument("schema", type=Path)
args = parser.parse_args()
case = json.loads(args.fixture.read_text(encoding="utf-8"))
jsonschema.validate(case, json.loads(args.schema.read_text(encoding="utf-8")))
name = case["nameUnit"] * case["nameRepeats"]
expression = '"' + case["expressionUnit"] * case["expressionRepeats"] + '"'
workbook = Workbook()
workbook.defined_names.add(DefinedName(name, attr_text=expression))
package = io.BytesIO()
workbook.save(package)
with ZipFile(package) as archive:
    root = etree.fromstring(archive.read("xl/workbook.xml"))
    stored = root.find(".//{*}definedName")
    assert stored.attrib["name"] == name
    assert stored.text == expression
assert load_workbook(package).defined_names[name].attr_text == expression

mark = "…"
limit = case["maximumPreviewBytes"]
for value in (name, expression):
    encoded = value.encode("utf-8")
    assert len(encoded) > limit
    preview = encoded[: limit - len(mark.encode("utf-8"))].decode("utf-8", "ignore") + mark
    assert len(preview.encode("utf-8")) <= limit
    assert value.startswith(preview[:-1]) and preview.endswith(mark)
print("PASS independent Unicode named expression custody and preview bounds")

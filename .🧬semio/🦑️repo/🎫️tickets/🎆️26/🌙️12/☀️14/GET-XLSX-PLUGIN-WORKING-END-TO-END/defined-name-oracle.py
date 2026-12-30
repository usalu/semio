"""Check defined-name scope and expression witnesses with openpyxl and lxml."""
from collections import Counter
from io import BytesIO
import json
from pathlib import Path
from sys import argv
from zipfile import ZipFile

from jsonschema import Draft202012Validator
from lxml import etree
from openpyxl import Workbook, load_workbook
from openpyxl.formula import Tokenizer
from openpyxl.workbook.defined_name import DefinedName

ticket = Path(__file__).parent
fixture_path = Path(argv[1]) if len(argv) > 1 else ticket / "defined-name-cases.json"
fixture = json.loads(fixture_path.read_text(encoding="utf-8"))
schema_path = Path(argv[2]) if len(argv) > 2 else ticket / "defined-name-cases.schema.json"
schema = json.loads(schema_path.read_text(encoding="utf-8"))
Draft202012Validator.check_schema(schema)
Draft202012Validator(schema).validate(fixture)
assert len(set(fixture["sheets"])) == len(fixture["sheets"])
assert len({(n["name"].casefold(), n["localSheetId"]) for n in fixture["names"]}) == len(fixture["names"])

book = Workbook()
book.active.title = fixture["sheets"][0]
for title in fixture["sheets"][1:]:
    book.create_sheet(title)
for item in fixture["names"]:
    index = item["localSheetId"]
    assert index is None or index < len(book.worksheets)
    name = DefinedName(item["name"], attr_text=item["expression"], hidden=item["hidden"])
    target = book.defined_names if index is None else book.worksheets[index].defined_names
    target.add(name)

payload = BytesIO()
book.save(payload)
if len(argv) > 3:
    Path(argv[3]).write_bytes(payload.getvalue())
payload.seek(0)
ns = {"s": "http://schemas.openxmlformats.org/spreadsheetml/2006/main"}
with ZipFile(payload) as package:
    root = etree.fromstring(package.read("xl/workbook.xml"))
    nodes = root.xpath("./s:definedNames/s:definedName", namespaces=ns)
    actual = Counter((node.get("name"), int(node.get("localSheetId")) if node.get("localSheetId") is not None else None, node.text, node.get("hidden", "0") in ("1", "true")) for node in nodes)
expected = Counter((item["name"], item["localSheetId"], item["expression"], item["hidden"]) for item in fixture["names"])
assert actual == expected, (actual, expected)

payload.seek(0)
loaded = load_workbook(payload)
assert loaded.sheetnames == fixture["sheets"]
for item in fixture["names"]:
    index = item["localSheetId"]
    owner = loaded.defined_names if index is None else loaded.worksheets[index].defined_names
    result = owner[item["name"]]
    assert result.attr_text == item["expression"]
    assert bool(result.hidden) == item["hidden"]
    assert result.localSheetId == index
    tokens = Tokenizer("=" + item["expression"]).items
    assert tokens
    if item["kind"] == "broken-reference":
        assert any(token.type == "OPERAND" and token.subtype == "ERROR" and token.value == "#REF!" for token in tokens)
    elif item["kind"] == "formula":
        assert any(token.type == "FUNC" and token.value == "SUM(" for token in tokens)
        assert not any(token.type == "OPERAND" and token.subtype == "ERROR" for token in tokens)
    else:
        assert any(token.type == "OPERAND" and token.subtype == "RANGE" for token in tokens)
assert fixture["names"][0]["name"] == fixture["names"][1]["name"] == fixture["names"][2]["name"]
assert {fixture["names"][i]["localSheetId"] for i in range(3)} == {None, 0, 1}
print(f"{len(fixture['names'])} defined names preserve workbook/sheet scope, hidden flag and expression witnesses")

"""Verify the worksheet move fixture against OpenPyXL ordering, tokenization and round-trip."""
import io
import json
from pathlib import Path
import sys

repo = Path.cwd()
sys.path.insert(0, str(next((repo / ".venv").glob("lib/python*/site-packages"), repo / ".venv/Lib/site-packages")))
from openpyxl import Workbook, load_workbook
from openpyxl.formula.tokenizer import Tokenizer
from openpyxl.utils.cell import range_boundaries

fixture = repo / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/↕️sheet-span/🔣️.json"
data = json.loads(fixture.read_text())

def references(expression, order):
    for token in Tokenizer("=" + expression).items:
        if token.subtype != "RANGE":
            continue
        qualifier, address = token.value.rsplit("!", 1)
        left, top, right, bottom = range_boundaries(address)
        assert (left is None or left <= 1 <= right) and (top is None or top <= 1 <= bottom)
        names = qualifier.strip("'").replace("''", "'").split(":")
        if len(names) == 1:
            yield names
        else:
            assert len(names) == 2
            start, end = sorted(order.index(name) for name in names)
            yield order[start:end + 1]

for case in data["cases"]:
    book = Workbook()
    result = book.active
    result.title = "Result"
    values = {row["name"]: row["value"] for row in data["sheets"]}
    for index, (name, value) in enumerate(values.items()):
        book.create_sheet(name, index)["A1"] = value
    before = book.sheetnames
    original_members = list(references(case["formula"], before))
    assert sum(values[name] for group in original_members for name in group) == case["before"]
    book.move_sheet(case["move"], offset=case["index"] - before.index(case["move"]))
    after = book.sheetnames
    assert after == [*case["order"], "Result"]
    actual_members = list(references(case["expected"], after))
    assert sum(values[name] for group in actual_members for name in group) == case["after"]
    if case["expected"] != case["formula"]:
        assert actual_members[0] == [name for name in original_members[0] if name != case["move"]]
        assert actual_members[1:] == original_members[1:]
    result["A1"] = "=" + case["expected"]
    stream = io.BytesIO()
    book.save(stream)
    stream.seek(0)
    reopened = load_workbook(stream)
    assert reopened.sheetnames == after and reopened["Result"]["A1"].value == result["A1"].value
    reopened.close()
    print(case["id"], case["after"])

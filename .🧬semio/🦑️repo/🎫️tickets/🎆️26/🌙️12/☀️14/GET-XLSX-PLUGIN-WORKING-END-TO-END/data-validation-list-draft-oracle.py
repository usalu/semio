import io
import json
from pathlib import Path
from openpyxl import Workbook, load_workbook

fixture = json.loads(Path(__file__).with_name("data-validation-list-draft-cases.json").read_text())
types = {"text":"s", "blank":"n", "number":"n", "boolean":"b", "formula":"f"}
for case in fixture["drafts"]:
    book = Workbook()
    book.active["A1"] = case["stored"]
    data = io.BytesIO()
    book.save(data)
    data.seek(0)
    cell = load_workbook(data).active["A1"]
    assert cell.value == case["stored"] and cell.data_type == types[case["storedKind"]], case["id"]
print(f"{len(fixture['drafts'])} typed-value custody cases passed; openpyxl does not infer keystrokes or apply alerts")

import json
import re
import sys
from pathlib import Path

from openpyxl import load_workbook


def spreadsheet_text(value):
    return re.sub(r"_[xX]([0-9a-f]{4})_", lambda match: chr(int(match.group(1), 16)), value, flags=re.I)


root = Path.cwd()
artifacts = Path(sys.argv[1])
fixture = json.loads((root / "✏️s/🔌️plugins/📑️tender/🧪️tests/commercial-workbook.json").read_text(encoding="utf-8"))
report = fixture["report"]
for language in ["en", "de"]:
    book = load_workbook(artifacts / f"source-review-{language}.xlsx")
    assert book.sheetnames == fixture["tabs"][language]
    overview, terms, positions = book.worksheets
    assert overview["A1"].value == fixture["overview"]["title" if language == "en" else "germanTitle"]
    assert overview["B8"].value == report["doc"]["client"]
    assert overview["B8"].data_type == "s"
    assert overview["B7"].value == report["doc"]["number"]
    assert overview["A1"].fill.fgColor.rgb == "FF153D45"
    for sheet in book.worksheets:
        assert sheet.freeze_panes == "A4"
        assert not any(cell.data_type == "f" for row in sheet for cell in row)
    assert terms.auto_filter.ref == f"A3:H{3 + len(report['fields'])}"
    assert positions.auto_filter.ref == f"A3:I{3 + len(report['doc']['items'])}"
    assert terms["D6"].value == ("Quantity" if language == "en" else "Menge")
    for i, field in enumerate(report["fields"], 4):
        assert (terms[f"C{i}"].value or "") == field["code"]
        assert terms[f"E{i}"].value == field["key"]
        assert spreadsheet_text(terms[f"G{i}"].value) == field["value"]
        assert terms[f"G{i}"].data_type == "s"
    for i, expected in enumerate(fixture["positions"], 4):
        assert [positions[f"{col}{i}"].value for col in "BCDEFG"] == expected[1:]
        assert all(positions[f"{col}{i}"].data_type == "s" for col in "DEFG" if positions[f"{col}{i}"].value is not None)

long = load_workbook(artifacts / "source-review-long.xlsx")["Source terms"]
assert long["G4"].value == fixture["long"]["fill"] * fixture["long"]["size"]
assert long["G5"].value == fixture["long"]["tail"]
assert long["H5"].value == "2"
print("openpyxl verified both languages, source literals, stated figures, styles, and continuation rows.")

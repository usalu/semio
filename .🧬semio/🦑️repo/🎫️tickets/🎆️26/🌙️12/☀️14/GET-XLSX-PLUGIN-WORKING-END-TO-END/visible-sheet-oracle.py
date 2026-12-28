"""📘 Validate the workbook visibility vectors with openpyxl."""
from io import BytesIO
from pathlib import Path
import json

from openpyxl import Workbook, load_workbook


def main():
    source = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧪️tests/🧫️fixtures/visible-worksheet-removal.json")
    cases = json.loads(source.read_text(encoding="utf-8"))
    for number, row in enumerate(cases, 1):
        workbook = Workbook()
        workbook.active.title = "First"
        workbook.create_sheet("Second")
        for sheet, state in zip(workbook.worksheets, row["states"], strict=True):
            if state is not None:
                sheet.sheet_state = state
        try:
            original = BytesIO()
            workbook.save(original)
            original.seek(0)
            edited = load_workbook(original)
            del edited[row["remove"]]
            result = BytesIO()
            edited.save(result)
            result.seek(0)
            remaining = load_workbook(result).sheetnames
        except (ValueError, IndexError):
            assert row["refused"], (number, row)
            remaining = workbook.sheetnames
        else:
            assert not row["refused"], (number, row)
        assert remaining == row["remaining"], (number, remaining)
    print(f"openpyxl matched {len(cases)} worksheet visibility cases")


if __name__ == "__main__":
    main()

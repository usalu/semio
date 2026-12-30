"""🧪 Ensure independent fixture inspection rejects invalid navigation geometry."""
import subprocess
import sys
from pathlib import Path
from openpyxl import load_workbook

here = Path(__file__).parent
out = here / "🗑️generated" / "editor-hidden-oracle-check"
out.mkdir(parents=True, exist_ok=True)
oracle = here / "editor-hidden-oracle.py"
source = out / "input.xlsx"
def check(mode, path):
    return subprocess.run([sys.executable, str(oracle), mode, str(path)], capture_output=True, text=True)
assert check("create", source).returncode == 0
assert check("check", source).returncode == 0
for case in ("row", "column", "pane", "value", "extra"):
    book = load_workbook(source)
    sheet = book["Visible"]
    if case == "row": sheet.row_dimensions[2].hidden = False
    elif case == "column": sheet.column_dimensions["B"].hidden = False
    elif case == "pane": sheet.freeze_panes = "B2"
    elif case == "value": sheet["C40"] = "wrong"
    else: sheet["D6"] = "unexpected"
    target = out / f"{case}.xlsx"
    book.save(target)
    book.close()
    assert check("check", target).returncode != 0, case
print("hidden editor fixture and negative oracle cases: pass")

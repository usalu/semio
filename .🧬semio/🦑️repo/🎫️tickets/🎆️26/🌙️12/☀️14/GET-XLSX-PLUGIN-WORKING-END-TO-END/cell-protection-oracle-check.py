"""🧪 Exercise the protected-cell oracle against correct and altered workbooks."""
import subprocess
import sys
from pathlib import Path
from openpyxl import load_workbook
from openpyxl.styles import Protection

here = Path(__file__).parent
out = here / "🗑️generated" / "cell-protection-oracle-check"
out.mkdir(parents=True, exist_ok=True)
oracle = here / "cell-protection-oracle.py"
source = out / "input.xlsx"
def check(mode, path):
    return subprocess.run([sys.executable, str(oracle), mode, str(path)], capture_output=True, text=True)
assert check("create", source).returncode == 0
assert check("input", source).returncode == 0
book = load_workbook(source)
book["Protected"]["B1"] = "changed open"
expected = out / "expected.xlsx"
book.save(expected)
book.close()
assert check("export", expected).returncode == 0
for case in ("unprotected", "wrong_locked_value", "wrong_unlocked_style", "wrong_unlocked_value"):
    book = load_workbook(expected)
    sheet = book["Protected"]
    if case == "unprotected": sheet.protection.sheet = False
    elif case == "wrong_locked_value": sheet["A1"] = "wrong"
    elif case == "wrong_unlocked_style": sheet["B1"].protection = Protection(locked=True)
    else: sheet["B1"] = "wrong"
    target = out / f"{case}.xlsx"
    book.save(target)
    book.close()
    assert check("export", target).returncode != 0, case
print("cell protection oracle input, expected output and negative cases: pass")

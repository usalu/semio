"""🧪 Ensure the independent workbook oracle rejects unlocked and mutated files."""
import subprocess
import sys
from pathlib import Path
from openpyxl import load_workbook

here = Path(__file__).parent
out = here / "🗑️generated" / "structure-oracle-check"
out.mkdir(parents=True, exist_ok=True)
oracle = here / "structure-protection-fixture.py"
source = out / "locked.xlsx"
def check(mode, path):
    return subprocess.run([sys.executable, str(oracle), mode, str(path)], capture_output=True, text=True)
assert check("create", source).returncode == 0
assert check("check", source).returncode == 0
for case in ("unlocked", "changed", "reordered"):
    book = load_workbook(source)
    if case == "unlocked":
        book.security.lockStructure = False
    elif case == "changed":
        book["Alpha"]["A1"] = "wrong"
    else:
        book.move_sheet("Beta", offset=-1)
    target = out / f"{case}.xlsx"
    book.save(target)
    book.close()
    assert check("check", target).returncode != 0, case
print("structure oracle rejects unlocked, changed and reordered workbooks: pass")

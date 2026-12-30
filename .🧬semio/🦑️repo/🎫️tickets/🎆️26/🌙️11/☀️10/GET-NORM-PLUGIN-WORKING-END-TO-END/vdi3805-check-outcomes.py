"""🚦️ Runs every row of the VDI 3805 check-outcome feature against its Python oracle, without the test host."""
import importlib.util
import json
import pathlib
import subprocess
import sys

ANY = next(path for path in pathlib.Path(__file__).resolve().parents if (path / "✏️s").is_dir()) / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any"
ROWS = [[cell.strip() for cell in line.split("|")[1:-1]] for line in (ANY / "🧪️tests/🚦️check-outcome-vdi3805-1/🥒️.feature").read_text(encoding="utf-8").splitlines() if "shared://" in line and "|" in line]
failed = 0
for name, fixture, check, status, utilisation, tolerance in ROWS:
    path = ANY / "🧪️tests/🧫️fixtures" / fixture.removeprefix("shared://")
    answer = json.loads(subprocess.run([sys.executable, "-I", str(ANY / "🔮️oracles/🚦️check-outcome/🐍️.py"), str(path)], capture_output=True, check=True, text=True).stdout)
    found = next(row for row in answer["checks"] if row["id"] == check)
    held = found["status"] == status and abs(found["utilization"] - float(utilisation)) <= float(tolerance) * float(utilisation)
    failed += not held
    print("ok  " if held else "FAIL", name, found["status"], found["utilization"])
print(len(ROWS), "rows,", failed, "failed")
sys.exit(failed)

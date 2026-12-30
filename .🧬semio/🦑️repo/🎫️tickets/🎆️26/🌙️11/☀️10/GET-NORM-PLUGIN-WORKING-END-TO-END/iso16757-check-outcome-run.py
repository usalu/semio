"""🐍️ Runs the Python side of the ISO 16757 check-outcome case for every row of its feature and compares it with the row. Usage: python <script>."""
import importlib.util
from pathlib import Path
import re
import sys

root = next(parent for parent in Path(__file__).resolve().parents if (parent / "CLAUDE.md").exists())
subset = next((root / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757").glob("🏅*/🔖*/🪆*/✳*"))
case = subset / "🧪️tests/🚦️check-outcome-iso16757-1"
spec = importlib.util.spec_from_file_location("case", case / "🐍️.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
steps = module._layer()
rows = [line for line in re.findall(r"^\s*\|(.*)\|\s*$", (case / "🥒️.feature").read_text(), re.M) if "shared://" in line]
failed = 0
for line in rows:
    name, fixture, check, status, utilisation, tolerance = [cell.strip() for cell in line.split("|")]
    got = steps.check_outcome(module.outcomes(steps, subset / "🧪️tests/🧫️fixtures" / fixture.removeprefix("shared://")), check)
    holds = got["status"] == status and abs(got["utilisation"] - float(utilisation)) <= float(tolerance) * float(utilisation)
    failed += not holds
    print("pass" if holds else "FAIL", name, got)
print("%d of %d rows pass" % (len(rows) - failed, len(rows)))
sys.exit(bool(failed or not rows))

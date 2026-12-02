"""🔢 Validate extreme ROUND results with independent arbitrary-precision arithmetic."""
from pathlib import Path
import json
import sys

cache = Path.home() / ".cache/uv/archive-v0"
sys.path[:0] = [str(p) for p in cache.glob("*") if (p / "mpmath/__init__.py").is_file()]
import mpmath as mp

base = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
fixture = next(base.rglob("🧮️formula-recalculation/🔢️round-extremes.json"))
mp.mp.dps = 80
for case in json.loads(fixture.read_text())["cases"]:
    number = mp.mpf(case["number"])
    factor = mp.power(10, int(case["digits"]))
    shifted = number * factor
    actual = mp.sign(shifted) * mp.floor(abs(shifted) + mp.mpf("0.5")) / factor
    assert mp.almosteq(actual, mp.mpf(str(case["expected"]))), (case, actual)
print("mpmath matched all extreme ROUND fixture cases")

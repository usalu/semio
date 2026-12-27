from decimal import Decimal
import json
from pathlib import Path

root = Path(__file__).resolve().parents[7]
cases = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/📐️geometry/🧪️tests/camera-cases.json"
for case in json.loads(cases.read_text(encoding="utf-8"), parse_float=Decimal, parse_int=Decimal):
    low, high = case["min"], case["max"]
    center = [(a + b) / 2 for a, b in zip(low, high)]
    extent = max(b - a for a, b in zip(low, high))
    extent = max(extent, Decimal("0.1")) if extent else Decimal(1)
    position = [c + extent * d for c, d in zip(center, map(Decimal, ("1.5", "-1.5", "1.2")))]
    assert center == case["target"]
    assert position == case["position"]
print("camera cases agree with decimal arithmetic")

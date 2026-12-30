"""📐 Verify independent exact-decimal PNG raster geometry laws."""
import json
from decimal import Decimal
from fractions import Fraction
from math import ceil
from pathlib import Path
import sys

fixture = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"), parse_float=Decimal)
for case in fixture["directRaster"]:
    number = Decimal(case["scale"])
    dimensions = None
    if number.is_finite() and 0 < number <= 16:
        ratio = Fraction(number)
        dimensions = [max(1, ceil(side * ratio)) for side in (10, 11)]
    assert case["pixels"] == dimensions, case
print(f"Independent exact-decimal oracle: {len(fixture['directRaster'])} scales")

from decimal import Decimal
from pathlib import Path
import json
import math
import random
import struct
import sys

model = json.loads(Path(sys.argv[1]).read_text())
cases = model["cases"]
sample = random.Random(21)
cases += [{"bits": f"{sample.getrandbits(64):016x}"} for _ in range(4096)]
longest = 0
for row in cases:
    bits = bytes.fromhex(row["bits"])
    value = struct.unpack(">d", bits)[0]
    if "unsupported" in row:
        assert not math.isfinite(value), row["bits"]
    if not math.isfinite(value):
        continue
    fixed = format(Decimal(repr(value)), "f")
    mantissa = fixed.removeprefix("-")
    whole, _, fraction = mantissa.partition(".")
    fraction = fraction.rstrip("0")
    canonical = ("-" if fixed.startswith("-") else "") + whole + "." + fraction
    longest = max(longest, len(canonical))
    coefficient = whole + fraction
    assert len(canonical) <= model["fixed_buffer_bytes"], row["bits"]
    assert struct.pack(">d", float(canonical)) == bits, row["bits"]
    if "coefficient" in row:
        assert coefficient == row["coefficient"], row["bits"]
    if "coefficient_bytes" in row:
        assert len(coefficient) == row["coefficient_bytes"], row["bits"]
    if "scale" in row:
        assert len(fraction) == row["scale"], row["bits"]
        assert fixed.startswith("-") == row.get("negative", False), row["bits"]
print(f"{len(cases)} binary64 vectors checked, largest fixed spelling was {longest} bytes")

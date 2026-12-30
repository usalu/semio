"""🌦️ Check the exact Denver EPW against prospective EnergyPlus outdoor limits."""
import csv
import hashlib
import io
from pathlib import Path
import sys

raw = Path(sys.argv[1]).read_bytes()
assert hashlib.sha256(raw).hexdigest() == "1d0402144460a26265555a18a9cdfe4f0f7d9b4f57d6194847af7959b518571f"
rows = list(csv.reader(io.StringIO(raw.decode("utf-8"))))[8:]
assert len(rows) == 8760
temperature = [float(row[6]) for row in rows]
wind = [float(row[21]) for row in rows]
assert all(-100 <= value <= 100 for value in temperature)
assert all(0 <= value <= 40 for value in wind)
print(f"8760 records; dry bulb {min(temperature)}..{max(temperature)} C; wind {min(wind)}..{max(wind)} m/s; indoor and delta limits unverified")

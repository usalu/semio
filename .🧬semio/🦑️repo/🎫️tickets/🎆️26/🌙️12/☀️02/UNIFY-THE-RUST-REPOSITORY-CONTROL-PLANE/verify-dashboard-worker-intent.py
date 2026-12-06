"""🔎 Independently check the dashboard worker discovery decisions."""
import csv
from pathlib import Path

root = next(parent for parent in Path(__file__).resolve().parents if (parent / "Cargo.toml").is_file())
fixture = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/📊️fleet/🧬️pending-worker.tsv"
with fixture.open(encoding="utf-8", newline="") as stream:
    rows = list(csv.DictReader(stream, delimiter="\t"))
assert len(rows) == 8
for row in rows:
    expected = "Discard" if row["same"] == "0" or row["focused"] == "0" else "Open" if row["found"] == "1" else "Wait" if row["discovering"] == "1" else "Unavailable"
    assert row["decision"] == expected, row
print(f"{len(rows)} independent CSV decisions passed")

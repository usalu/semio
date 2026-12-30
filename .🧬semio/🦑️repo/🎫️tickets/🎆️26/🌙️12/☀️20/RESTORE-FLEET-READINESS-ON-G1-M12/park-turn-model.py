"""🅿️ Check a non-authoritative park/retirement turn-classification specification."""
import json
from pathlib import Path

def mode(row):
    """🚦 Classify a sampled view; a clear result is not a transition fence."""
    if not (row['connected'] and row['epochMatch'] and row['current'] and row['park'] == 'absent'): return 'hold'
    if row['retirement'] in ('active', 'retired'): return row['retirement']
    return 'hold'

rows = json.loads((Path(__file__).parent / 'park-turn-cases.json').read_text())
assert rows['version'] == 1
for row in rows['cases']:
    actual = mode(row)
    if actual != row['mode']: raise ValueError(f"{row['name']}: {actual}")
print(f"{len(rows['cases'])} specification cases passed; native daemon not run")

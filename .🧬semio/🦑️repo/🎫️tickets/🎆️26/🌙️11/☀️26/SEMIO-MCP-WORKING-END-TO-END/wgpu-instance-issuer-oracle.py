"""🪪️ Independently checks native instance exhaustion using SQLite integer arithmetic."""
import json
import sqlite3
from pathlib import Path

root = Path(__file__).resolve().parents[7]
fixture = root / '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/instance-issuer.json'
cases = json.loads(fixture.read_text())['cases']
db = sqlite3.connect(':memory:')
for case in cases:
    current = case['next']
    actual = []
    for _ in case['expected']:
        value = db.execute('SELECT CASE WHEN ? < 4294967295 THEN ? ELSE NULL END', (current, current)).fetchone()[0]
        actual.append(value)
        if value is not None:
            current = value + 1
    assert actual == case['expected'], case['id']
print(f'{len(cases)} checked instance issuance cases passed')

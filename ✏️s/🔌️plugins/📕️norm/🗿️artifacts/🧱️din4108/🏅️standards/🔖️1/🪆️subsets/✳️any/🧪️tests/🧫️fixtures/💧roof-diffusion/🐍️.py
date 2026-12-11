"""🧪 Independent SQLite evaluation of the DIN roof diffusion fixture."""

import json
import sqlite3
from pathlib import Path

cases = json.loads(Path(__file__).with_name("🔣️.json").read_text(encoding="utf-8"))["cases"]
connection = sqlite3.connect(":memory:")
for case in cases:
    result = connection.execute(
        """SELECT coalesce(trim(json_extract(?1, '$.element')) <> ''
        AND json_extract(?1, '$.figure') IN ('13', '14')
        AND json_extract(?1, '$.basis') = 'confirmed'
        AND ((json_extract(?1, '$.route') = 'insulation' AND json_extract(?1, '$.layer3') >= 1500)
          OR (json_extract(?1, '$.route') = 'barrier' AND json_extract(?1, '$.layer4') >= 1500
          AND json_extract(?1, '$.water') = 'excluded')), 0)""",
        (json.dumps(case),),
    ).fetchone()[0]
    assert bool(result) == case["expected"], case
print(f"SQLite oracle: {len(cases)} cases passed")

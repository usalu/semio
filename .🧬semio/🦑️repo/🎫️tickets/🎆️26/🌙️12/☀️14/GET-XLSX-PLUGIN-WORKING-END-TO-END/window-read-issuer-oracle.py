import json
from pathlib import Path
import sys
import jsonschema
root = Path(sys.argv[1])
rows = json.loads((root / '🔣️.json').read_text())
schema = json.loads((root / '🧬️schema.json').read_text())
jsonschema.validate(rows, schema)
for row in rows:
    assert row['accepted'] == (row['issuer'] and row['source'] and row['operation']), row['name']
print(f"{len(rows)} issuer cases passed")

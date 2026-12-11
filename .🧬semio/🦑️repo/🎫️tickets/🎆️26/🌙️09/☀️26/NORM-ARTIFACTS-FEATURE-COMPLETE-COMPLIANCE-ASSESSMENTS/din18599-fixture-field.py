from pathlib import Path
import json
import re

base = Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any')
paths = list((base / '🧪️tests/🧫️fixtures/🧬️mutations').rglob('*.json'))
paths += list((base / '🎬️scene/🧪️tests/🧫️fixtures').rglob('*.json'))
count = 0
for path in paths:
    source = path.read_text()
    updated = re.sub(r'(?m)^(\s*)"fc": ([^\n]+),\n(?!\s*"transparentAreaRatio")', r'\1"fc": \2,\n\1"transparentAreaRatio": null,\n', source)
    if updated != source:
        json.loads(updated)
        path.write_text(updated)
        count += 1
print(count)

"""📐 Align geometry variant field names with the authored camelCase wire contract."""
from pathlib import Path
root = Path(__file__).resolve().parents[7]
base = root / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot'
for name in ('🔣️.json', '🟦️.ts'):
    path = base / name
    s = path.read_text(encoding='utf-8')
    assert 'rotation_deg' in s and 'geometry_id' in s
    path.write_text(s.replace('rotation_deg','rotationDeg').replace('geometry_id','geometryId'), encoding='utf-8')
path = base / '📐️part-2-geometry/🦀️.rs'
s = path.read_text(encoding='utf-8')
old = '#[value(tag = "node", rename_all = "camelCase")]'
assert s.count(old) == 1
path.write_text(s.replace(old, '#[value(tag = "node", rename_all = "camelCase", rename_all_fields = "camelCase")]'), encoding='utf-8')

"""📇 Align catalogue variant field names with the authored camelCase wire contract."""
from pathlib import Path
root = Path(__file__).resolve().parents[7]
base = root / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot'
for name in ('🔣️.json', '🟦️.ts'):
    path = base / name
    s = path.read_text(encoding='utf-8')
    assert 'list_id' in s and 'target_id' in s
    path.write_text(s.replace('list_id','listId').replace('target_id','targetId'), encoding='utf-8')
path = base / '🧱️catalogue-core/🦀️.rs'
s = path.read_text(encoding='utf-8')
old = '#[value(tag = "kind", rename_all = "camelCase")]\npub enum CatalogueValue'
assert s.count(old) == 1
path.write_text(s.replace(old, '#[value(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]\npub enum CatalogueValue'), encoding='utf-8')
path = base / '🛬️native-syntax/🦀️.rs'
s = path.read_text(encoding='utf-8')
assert s.count('"list_id"') == 2 and s.count('"target_id"') == 2
path.write_text(s.replace('"list_id"','"listId"').replace('"target_id"','"targetId"'), encoding='utf-8')

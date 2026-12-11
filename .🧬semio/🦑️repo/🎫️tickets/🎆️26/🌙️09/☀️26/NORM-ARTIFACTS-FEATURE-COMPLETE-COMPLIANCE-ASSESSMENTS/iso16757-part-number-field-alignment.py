"""🔢 Align part-number variant field names with the authored camelCase wire contract."""
from pathlib import Path
root = Path(__file__).resolve().parents[7]
base = root / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot'
for name in ('🔣️.json', '🟦️.ts'):
    path = base / name
    s = path.read_text(encoding='utf-8')
    assert 'output_column' in s and 'function_id' in s
    path.write_text(s.replace('output_column','outputColumn').replace('function_id','functionId'), encoding='utf-8')
path = base / '🔄️part-5-exchange/🦀️.rs'
s = path.read_text(encoding='utf-8')
old = '#[value(tag = "kind", rename_all = "camelCase")]\npub enum PartNumberRule'
assert s.count(old) == 1
path.write_text(s.replace(old, '#[value(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]\npub enum PartNumberRule'), encoding='utf-8')
path = base / '🛬️native-syntax/🦀️.rs'
s = path.read_text(encoding='utf-8')
assert s.count('"output_column"') == 2 and s.count('"function_id"') == 2
path.write_text(s.replace('"output_column"','"outputColumn"').replace('"function_id"','"functionId"'), encoding='utf-8')

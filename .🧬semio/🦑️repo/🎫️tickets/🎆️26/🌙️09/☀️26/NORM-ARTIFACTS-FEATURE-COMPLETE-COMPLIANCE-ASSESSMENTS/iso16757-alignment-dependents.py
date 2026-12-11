"""🧪 Align native preflight and mutation fixtures with the variant field contract."""
from pathlib import Path
root = Path(__file__).resolve().parents[7]
base = root / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any'
path = base / '🚪️io/🪶️sqlite/📸️snapshot/📏️cells/🦀️.rs'
s = path.read_text(encoding='utf-8')
for old, new in [('"list_id"','"listId"'),('"target_id"','"targetId"'),('"output_column"','"outputColumn"'),('"function_id"','"functionId"')]:
    assert s.count(old) == 1
    s = s.replace(old,new)
path.write_text(s, encoding='utf-8')
for suffix in ('mutation','after','diff'):
    path = base / f'🧪️tests/🧫️fixtures/🧬️mutations/🧮️replace-part-number-rule/✅apply/🔣️.{suffix}.json'
    s = path.read_text(encoding='utf-8')
    assert s.count('"function_id"') == 1
    path.write_text(s.replace('"function_id"','"functionId"'), encoding='utf-8')

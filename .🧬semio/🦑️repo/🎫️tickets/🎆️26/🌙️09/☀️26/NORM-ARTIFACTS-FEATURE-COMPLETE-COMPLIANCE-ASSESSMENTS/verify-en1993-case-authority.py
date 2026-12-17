from pathlib import Path
import json, sqlite3

root = Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations')
names = ['➕️insert-case','➖️remove-case','🔢️change-case-number','🔤️change-case-text','🏷️change-case-label-en','🏷️change-case-label-de','📇️change-case-entry-id']
db = sqlite3.connect(':memory:')
db.execute('create table leaves(owner text, kind text unique, tag integer unique)')
for path in names:
    doc = json.loads((root / path / '🔣️.json').read_text())
    assert doc['owner'] == str(root / path)
    db.execute('insert into leaves values (?, ?, ?)', (doc['owner'], doc['semanticKind'], doc['binaryTag']))
assert db.execute('select group_concat(tag) from (select tag from leaves order by tag)').fetchone()[0] == '697,698,699,700,701,702,703'
print('Seven exact owners and unique wire tags 697–703 passed')

import csv
import pathlib
import sqlite3

root = next(p.parent for p in pathlib.Path(__file__).resolve().parents if p.name == '.🧬semio')
fixture = next(root.glob('✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/**/🔢️type5-limit/cases.tsv'))
db = sqlite3.connect(':memory:')
db.execute('CREATE TABLE nodes (shape TEXT, kind TEXT, valid INTEGER)')
for shape, kinds in {'box': ['box'], 'union3': ['union'] + ['box'] * 3, 'union4': ['union'] + ['box'] * 4, 'difference': ['difference', 'box', 'box'], 'unknown': ['custom'], 'empty': ['empty'], 'binding': ['binding', 'box'], 'invalid': ['invalid']}.items():
    db.executemany('INSERT INTO nodes VALUES (?, ?, ?)', [(shape, kind, int(kind in ('box', 'union'))) for kind in kinds])
with fixture.open(encoding='utf-8', newline='') as source:
    rows = list(csv.DictReader(source, delimiter='\t'))
for row in rows:
    count, status = db.execute("SELECT CASE WHEN min(valid) = 1 THEN sum(kind = 'box') END, CASE WHEN min(valid) = 0 THEN 'UnverifiedBasis' WHEN sum(kind = 'box') <= 3 THEN 'Pass' ELSE 'Fail' END FROM nodes WHERE shape = ?", (row['shape'],)).fetchone()
    assert status == row['status'] and ('' if count is None else str(count)) == row['count'], row['id']
print(f'{len(rows)} Type 5 cases matched SQLite')

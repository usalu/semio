"""🎫 Verify chronological and leaf-name selection against SQLite."""
import json, sqlite3
from pathlib import Path
root=next(p for p in Path(__file__).resolve().parents if (p/'Cargo.toml').exists())
fixture=json.loads(next(root.glob('🧰️framework/🛍️products/*repo/*modules/🎫️tickets/🧪️tests/🧫️fixtures/newest-ticket.json')).read_text())
db=sqlite3.connect(':memory:')
db.execute('create table tickets(date text, slug text, leaf text, title text)')
for row in fixture['rows']:
    d=row['id'].split('/',3)
    db.execute('insert into tickets values (?,?,?,?)',('/'.join(d[:3]),d[3],d[3].split('/')[-1],row.get('title')))
for case in fixture['queries']+[{'slug':None,'title':fixture['latest']}]:
    result=db.execute('select title from tickets where title is not null and (?1 is null or slug=?1 or leaf=?1) order by date desc, slug desc limit 1',(case['slug'],)).fetchone()
    assert (result[0] if result else None)==case['title']
print('5 chronological selections verified')

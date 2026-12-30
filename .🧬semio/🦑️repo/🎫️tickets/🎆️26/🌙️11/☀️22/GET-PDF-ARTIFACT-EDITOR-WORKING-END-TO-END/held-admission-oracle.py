import json,sqlite3
from pathlib import Path
cases=json.loads(Path(__file__).with_name('held-admission-vectors.json').read_text())['cases']
db=sqlite3.connect(':memory:')
for c in cases:
 result=db.execute('''select case when :reservation in ('none','other-entry') then 'picker'
 when :reservation!='valid' or :state!='waiting' or :controller=0 or :route=0 or :current=0 or :ownerMatch=0 then 'rejected' else 'held' end''',c).fetchone()[0]
 assert result==c['expected'],c['name']
print(f'{len(cases)} independent SQLite admission cases passed')

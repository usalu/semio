import json,pathlib,sqlite3
cases=json.loads(pathlib.Path(__file__).with_name('find-replace-guard-vectors.json').read_text())['cases']
for c in cases:
 db=sqlite3.connect(':memory:');db.execute('create table hit(pos integer primary key,id text)');db.executemany('insert into hit values(?,?)',enumerate(c['current']));at=0 if c['active'] is None else c['active'];shown=c['shown'][at] if at<len(c['shown']) else None;row=db.execute('select id from hit where pos=?',(at,)).fetchone();candidate=row[0] if row else None
 accepted=c['shownRev']==c['currentRev'] and c['shownOwner']==c['currentOwner'] and shown is not None and candidate==shown
 assert (candidate if accepted else None)==c['expected'],c['id'];db.close()
print(f'{len(cases)} independent SQLite displayed-target admission cases passed')

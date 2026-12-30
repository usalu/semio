import json, sqlite3
from pathlib import Path
cases=json.loads(Path(__file__).with_name('replace-resolved-vectors.json').read_text())['cases']
for case in cases:
 db=sqlite3.connect(':memory:')
 db.executescript('create table runs(id text primary key, text text); create table targets(seq integer primary key,id text,original text); create table edits(target integer, seq integer,start integer,end integer,expected text,replacement text);')
 db.executemany('insert into runs values(?,?)',case['state']['runs'].items())
 for i,t in enumerate(case['plan']['targets']):
  db.execute('insert into targets values(?,?,?)',(i,t['id'],t['original']))
  db.executemany('insert into edits values(?,?,?,?,?,?)',[(i,j,e['start'],e['end'],e['expected'],e['replacement']) for j,e in enumerate(t['edits'])])
 invalid=db.execute('''
 with ordered as (select *,coalesce(lag(end) over(partition by target order by seq),0) previous from edits)
 select (select count(*) from (select id from targets group by id having count(*)>1)) +
 (select count(*) from targets t left join runs r on r.id=t.id where r.id is null or r.text!=t.original or not exists(select 1 from edits e where e.target=t.seq)) +
 (select count(*) from ordered e join targets t on t.seq=e.target join runs r on r.id=t.id where e.start<e.previous or e.start<0 or e.end<=e.start or e.end>length(cast(r.text as blob)) or hex(substr(cast(r.text as blob),e.start+1,e.end-e.start))!=hex(cast(e.expected as blob)))
 ''').fetchone()[0]
 result=None
 if invalid==0 and case['state']['revision']==case['plan']['revision']:
  result=dict(case['state']['runs'])
  for t in case['plan']['targets']:
   data=t['original'].encode('utf-8');parts=[];end=0
   for start,stop,repl in db.execute('select start,end,replacement from edits where target=(select seq from targets where id=?) order by seq',(t['id'],)):
    parts.extend([data[end:start],repl.encode('utf-8')]);end=stop
   parts.append(data[end:]);result[t['id']]=b''.join(parts).decode('utf-8')
 assert result==case['expected'],(case['name'],result)
 db.close()

def offsets(text, query, fold):
 needle=''.join(fold(c) for c in query);mapping=[]
 for i,c in enumerate(text): mapping.extend((v,i) for v in fold(c))
 result=[]
 for start in range(len(mapping)-len(needle)+1):
  end=start+len(needle)
  if ''.join(c for c,_ in mapping[start:end])==needle and (start==0 or mapping[start-1][1]!=mapping[start][1]) and (end==len(mapping) or mapping[end-1][1]!=mapping[end][1]): result.append(start)
 return result
assert offsets('Straße ss','ss',str.lower)==[7]
assert offsets('Straße ss','ss',str.casefold)==[4,8]
assert offsets('ß','s',str.casefold)==[]
print(f'{len(cases)} independent SQLite byte-range cases passed; changed folding yields [7] versus [4,8]')

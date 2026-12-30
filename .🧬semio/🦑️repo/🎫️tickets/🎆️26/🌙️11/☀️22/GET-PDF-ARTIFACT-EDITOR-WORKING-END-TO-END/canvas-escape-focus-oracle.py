import json,pathlib,sqlite3
p=pathlib.Path(__file__).parent;cases=json.loads((p/'canvas-escape-focus-cases.json').read_text());db=sqlite3.connect(':memory:')
db.execute('create table cases(name text,key text,target text,gesture integer,draft integer,prevented integer,stopped integer)')
for c in cases:db.execute('insert into cases values(?,?,?,?,?,?,?)',tuple(c[k] for k in ('name','key','target','gesture','draft','prevented','stopped')))
for name,draft,prevented,stopped,actual,consume in db.execute("select name,draft,prevented,stopped,(key='Escape' and gesture=0 and target in ('shell','canvas','child')),(key='Escape' and gesture=1) from cases"):
 assert (draft,prevented,stopped)==(actual,consume,consume),name
print('Independent SQLite focus oracle: %d cases passed'%len(cases))

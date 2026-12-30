import json,pathlib,sqlite3
v=json.loads(pathlib.Path(__file__).with_name('replace-forward-authority-vectors.json').read_text());a=v['actual'];db=sqlite3.connect(':memory:');db.execute('create table owner(instance integer, document text, revision blob)');db.execute('insert into owner values(?,?,?)',(a['instance'],a['document'],bytes.fromhex(a['revision'])))
results=[]
for c in v['cases']:
 x=c['claim'];rev=x.get('revision');valid=set(x)=={'instance','document','revision'} and type(x.get('instance')) is int and x['instance']>0 and isinstance(x.get('document'),str) and bool(x['document']) and isinstance(rev,str) and len(rev)==64 and all(ch in '0123456789abcdef' for ch in rev)
 accepted=bool(valid and db.execute('select exists(select 1 from owner where instance=? and document=? and revision=?)',(x['instance'],x['document'],bytes.fromhex(rev))).fetchone()[0]);assert accepted==c['expected'],c['id'];results.append({'id':c['id'],'accepted':accepted})
print(json.dumps(results,separators=(',',':')))

import json,pathlib,sqlite3
v=json.loads(pathlib.Path(__file__).with_name('find-layer-toggle-scan-vectors.json').read_text());db=sqlite3.connect(':memory:');db.execute('create table objects(page integer,layer text,body text)');db.executemany('insert into objects values(:page,:layer,:text)',v['objects']);query=v['query'];before=db.execute('select body from objects where layer=? and instr(body,?)>0 order by page',('A',query)).fetchall();assert before[0][0]=='needle A';rows=[]
for scanned in range(v['chunk'],v['pages']+1,v['chunk']):
 hits=[r[0] for r in db.execute('select body from objects where layer=? and page<? and instr(body,?)>0 order by page',('B',scanned,query))];rows.append({'scanned':scanned,'active':None,'hits':hits})
assert rows==v['expected'];print(json.dumps({'query':query,'beforeFirst':before[0][0],'steps':rows},separators=(',',':')))

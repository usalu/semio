import json,math,pathlib,sqlite3
p=pathlib.Path(__file__).parent;cases=json.loads((p/'original-media-extent-cases.json').read_text());values={'zero':0,'minus-zero':-0.0,'fixture':657152,'maximum':8388608,'over':8388609,'fraction':1.5,'nan':float('nan'),'infinity':float('inf'),'negative':-1,'unsafe':9007199254740992};db=sqlite3.connect(':memory:')
for c in cases:
 x=values[c['value']]; actual=db.execute("select coalesce(typeof(?1) in ('integer','real') and ?1>=0 and ?1<=8388608 and ?1=cast(?1 as integer),0)",(x,)).fetchone()[0];assert bool(actual)==c['valid'],c['name']
print('Independent SQLite numeric extent oracle: %d cases passed'%len(cases))

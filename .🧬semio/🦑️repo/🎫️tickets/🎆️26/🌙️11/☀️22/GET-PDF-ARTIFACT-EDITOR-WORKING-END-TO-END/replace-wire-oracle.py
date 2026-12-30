import hashlib, json, runpy, sqlite3
from pathlib import Path
model = runpy.run_path(str(Path(__file__).with_name('replace-linear-plan-oracle.py')))
def canonical(x):
    return json.dumps(x, sort_keys=True, separators=(',', ':'), ensure_ascii=False).encode()
def digest(x):
    return hashlib.sha256(canonical(x)).hexdigest()
def wire(base, target):
    db=sqlite3.connect(':memory:')
    db.execute('create table op(side integer, i integer, value text, primary key(side,i))')
    for side, seq in enumerate((base,target)):
        db.executemany('insert into op values(?,?,?)', [(side,i,canonical(op).decode()) for i,op in enumerate(seq)])
    equal=lambda i,j: db.execute('select a.value=b.value from op a join op b on a.side=0 and b.side=1 where a.i=? and b.i=?',(i,j)).fetchone()[0] == 1
    n,m=len(base),len(target); prefix=0
    while prefix<min(n,m) and equal(prefix,prefix): prefix+=1
    suffix=0
    while suffix<min(n,m)-prefix and equal(n-suffix-1,m-suffix-1): suffix+=1
    end_a,end_b=n-suffix,m-suffix; a=b=prefix; splices=[]
    while a<end_a or b<end_b:
        if a<end_a and b<end_b and equal(a,b): a+=1;b+=1;continue
        choice=None
        for cost in range(1,min(512,(end_a-a)+(end_b-b))+1):
            for rem in range(min(cost,end_a-a)+1):
                ins=cost-rem
                if ins>end_b-b: continue
                length=min(3,end_a-a-rem,end_b-b-ins)
                if length and all(equal(a+rem+i,b+ins+i) for i in range(length)):
                    choice=(rem,ins);break
            if choice: break
        rem,ins=choice or (end_a-a,end_b-b)
        splices.append({'at':a,'remove':rem,'insert':target[b:b+ins]});a+=rem;b+=ins
    db.close(); return {'index':0,'base':digest(base),'result':digest(target),'splices':splices}
def apply(base, mutation):
    assert digest(base)==mutation['base']; out=[]; pos=0
    for s in mutation['splices']:
        assert pos<=s['at'] and s['at']+s['remove']<=len(base)
        out.extend(base[pos:s['at']]);out.extend(s['insert']);pos=s['at']+s['remove']
    out.extend(base[pos:]);assert digest(out)==mutation['result'];return out
for case in model['cases']:
    old=model['run'](case['ops'],case['edits'],False)[0]; new=model['run'](case['ops'],case['edits'],True)[0]
    old_wire=wire(case['ops'],old); new_wire=wire(case['ops'],new)
    assert old_wire==new_wire and apply(case['ops'],old_wire)==old,case['name']
base=[{'k':'x'},{'k':'a'},{'k':'a'},{'k':'z'}]; target=[{'k':'x'},{'k':'a'},{'k':'b'},{'k':'z'}]
mutation=wire(base,target)
assert mutation['splices']==[{'at':2,'remove':1,'insert':[{'k':'b'}]}]
assert mutation['splices']!=[{'at':1,'remove':1,'insert':[{'k':'a'}]},{'at':2,'remove':1,'insert':[{'k':'b'}]}]
print(f"{len(model['cases'])} mutation-wire model cases and resync negative passed")

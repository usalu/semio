import json,glob,os
from common import *
def pairs(x):
    d={}
    for k,v in x:
        assert k not in d,'duplicate key '+k
        d[k]=v
    return d
base=S+'/✏️s/🔌️plugins/🌊️flow/🧩️extensions'
n=0
for p in glob.glob(base+'/**/🌐️translations/🔣️.json',recursive=True):
    n+=1
    try:
        t=json.load(open(p),object_pairs_hook=pairs)
        def text(v,w): assert isinstance(v,dict) and set(v)=={'en','de'} and all(isinstance(s,str) and s.strip() for s in v.values()),w
        for k,e in t.items():
            assert set(e)<={'name','summary','group','channels','choices'},k+' unknown field'
            for f,v in e.items():
                if f in('channels','choices'):
                    for c,x in v.items(): text(x,f'{k}.{f}.{c}')
                else: text(v,f'{k}.{f}')
    except Exception as ex: print(rel(p),ex)
print(n,'translation files checked')

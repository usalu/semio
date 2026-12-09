import json,sys
from collections import OrderedDict
def L(p): return json.load(open(p),object_pairs_hook=OrderedDict)
def shape(v,path,out):
    if isinstance(v,dict):
        out[path]=list(v.keys())
        for k,x in v.items(): shape(x,path+"/"+(k if path.count("/")<2 else "*"),out)
    elif isinstance(v,list):
        for x in v[:1]: shape(x,path+"[]",out)
d=sys.argv[1]
for id in ["rates","memory","workers"]:
    a=L(f"{d}/readers-c-{id}-ts.json");b=L(f"{d}/readers-c-{id}-rs.json")
    b.pop("sources",None);[b.pop(k,None) for k in("version","atMs","workspace")]
    sa,sb={}, {}
    shape(a,"",sa);shape(b,"",sb)
    bad=0
    for p in sorted(set(sa)|set(sb)):
        if sa.get(p)!=sb.get(p):
            bad+=1
            if bad<=8: print(id,p,"\n TS",sa.get(p),"\n RS",sb.get(p))
    print(id,"shape-diffs",bad,"equal" if a==b else "values differ")

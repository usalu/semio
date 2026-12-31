#!/usr/bin/env python3
"""🧬️ mixed-calls.py <stage>: what could load cleanly and still behave wrongly while only a part of the stage's files has arrived. Names (1) exported functions whose head changes, with the files of the stage that call them, (2) JSON tables whose keys change, with the programs of the stage that import them. A list for reading, no verdict."""
import json,os,re,sys
S=os.path.expanduser("~/.local/share/semio/")+sys.argv[1]+"/";L=os.path.expanduser("~/Documents/semio/");b=json.load(open(S+"stage.json",encoding="utf8"))["bases"]
rd=lambda p:open(p,encoding="utf8").read() if os.path.isfile(p) else "";new={p:rd(S+"tree/"+p) for p in b};old={p:rd(L+p) for p in b};prod=lambda p:"🧪️tests" not in p
def heads(t):
    r={}
    for m in re.finditer(r"export (?:async )?(?:function\*? |const )(\w+)",t):
        i=m.end();k=t[i:i+1500];e=re.search(r"\{\s*\n|=>|;\n|\n\}",k);r[m[1]]=re.sub(r"\s+"," ",k[:e.start() if e else 300])
    return r
def keys(v,at=""):
    if isinstance(v,dict):
        for k,x in v.items():yield at+"/"+k;yield from keys(x,at+"/"+k)
    elif isinstance(v,list) and v:yield from keys(v[0],at+"[]")
for p in sorted(b):
    if not old[p] or not prod(p):continue
    if p.endswith(".ts"):
        o,n=heads(old[p]),heads(new[p])
        for f in sorted(set(o)&set(n)):
            if o[f]!=n[f]:
                u=[q for q in b if q!=p and prod(q) and re.search(r"\b"+f+r"\b",new[q]) and new[q].count(f)]
                print("HEAD",f,"|",p[-60:],"\n   old",o[f][:330],"\n   new",n[f][:330],"\n   used in the stage by",[(q[-48:],"call lines change" if [l for l in old[q].split(chr(10)) if f in l]!=[l for l in new[q].split(chr(10)) if f in l] else "same call") for q in u])
        g=[f for f in o if f not in n]
        if g:print("GONE",g,"|",p[-60:])
    elif p.endswith(".json"):
        o,n=set(keys(json.loads(old[p]))),set(keys(json.loads(new[p])))
        if o!=n:print("TABLE",p[-70:],"| new keys",sorted(n-o)[:12],"| gone",sorted(o-n)[:12])
print("programs and tables looked at:",sum(prod(p) for p in b),"of",len(b))

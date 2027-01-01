import sys,json,re,collections
S=sys.argv[1];sys.path.insert(0,S)
from heads import members;from syms import funcs
b=json.load(open(S+"/crates.json"));cl=set(open(S+"/closure.txt").read().split())
tot=collections.Counter();names=collections.defaultdict(list);suffix=re.compile(r"Cs[0-9A-Za-z]+_\d+[a-z0-9_]+$")
for c,v in b.items():
    if c not in cl:continue
    d=open(max(v)[3],"rb").read()
    for n,o,s in members(d):
        m=d[o:o+s]
        if m[:4]!=b"\0asm":continue
        imp,code,syms,sec=funcs(m);tot[c]+=sum(code);seen=set()
        for x,nm,f in syms:
            i=x-imp
            if 0<=i<len(code) and i not in seen:seen.add(i);names[suffix.sub("",nm.decode())].append((code[i],c))
json.dump(names,open(S+"/names.json","w"))
print("code in all rlibs",sum(tot.values())/1e6,"MB");
for c,s in tot.most_common(25):print(round(s/1e6,2),c)
once=sum(max(x[0] for x in v) for v in names.values());allb=sum(x[0] for v in names.values() for x in v)
print("by name without the crate that asked: all",allb/1e6,"each once",once/1e6)
pair=collections.Counter()
for v in names.values():
    k=tuple(sorted({x[1] for x in v}))
    if len(k)>1:pair[k if len(k)<4 else ("several",)]+=sum(x[0] for x in v)-max(x[0] for x in v)
for k,s in pair.most_common(12):print(round(s/1e6,2),k)

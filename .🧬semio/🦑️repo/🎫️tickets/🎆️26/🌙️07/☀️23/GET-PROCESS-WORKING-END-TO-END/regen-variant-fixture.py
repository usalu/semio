#!/usr/bin/env python3
"""🧬️ Rewrites the `variants` oracle of the process3d unit fixture from the declared enum variants (kebab-cased statement names)."""
import sys,re,json
S,F,LOG=sys.argv[1:4]
def variants(path,name):
    s=open(path).read();j=s.index("pub enum "+name+" {")+len("pub enum "+name+" {")
    s2=re.sub(r"(?m)^\s*//[^\n]*\n","",s[j:]);depth=1
    for k,c in enumerate(s2):
        depth+=(c=="{")-(c=="}")
        if depth==0:break
    out=[];d=0;cur=""
    for c in s2[:k]:
        if c in "{([":d+=1
        if c in "})]":d-=1
        cur+=c
        if d==0 and c==",":out.append(cur);cur=""
    out.append(cur)
    names=[re.match(r"[A-Za-z0-9]+",re.sub(r"#\[[^\]]*\]","",v).strip()) for v in out]
    return [re.sub(r"(?<=[a-z0-9])([A-Z])",r"-\1",m.group(0)).lower() for m in names if m]
new={"measureRecipe":variants(S+"/🪚️machines-and-catalogs/🦀️.rs","MeasureRecipe"),"workingSolid":variants(S+"/📐️document-records/🦀️.rs","WorkingSolid"),"processMeasure":variants(S+"/📐️document-records/🦀️.rs","ProcessMeasure")}
log=open(LOG,errors="replace").read()
m=re.search(r'left: \[("disc-cut"[^\]]*)\]',log)
if m:
    seen=re.findall(r'"([^"]+)"',m.group(1));print("log prefix matches:",new["measureRecipe"][:len(seen)-1]==seen[:-1] if m.group(1).endswith("…") else new["measureRecipe"][:len(seen)]==seen)
d=json.load(open(F));d["variants"]=new
open(F,"w").write(json.dumps(d,indent=2,ensure_ascii=False)+"\n")
print({k:len(v) for k,v in new.items()})

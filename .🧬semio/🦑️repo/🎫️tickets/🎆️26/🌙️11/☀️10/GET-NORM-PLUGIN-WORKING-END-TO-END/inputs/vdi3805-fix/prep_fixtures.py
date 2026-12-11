import json,os,re
base="stage/tree/"
done=0
for dp,dn,fn in os.walk(base):
    for f in fn:
        p=os.path.join(dp,f); raw=open(p,encoding="utf-8").read()
        if f.endswith(".json"):
            if p.endswith("🧬️schema/🔣️.json") or p.endswith("📸️snapshot/🔣️.json") and "fixtures" not in p: continue
            if p.endswith("🧪️tests/🧫️fixtures/🔣️.json") and "sqlite" in p:
                new,k=re.subn(r'\n "index":\{"entries":\[.*?\]\},(?=\n)',"",raw,flags=re.S); assert k==1; open(p,"w",encoding="utf-8").write(new); done+=1; continue
            d=json.loads(raw)
            if isinstance(d,dict) and isinstance(d.get("index"),dict) and "entries" in d["index"]:
                del d["index"]
                open(p,"w",encoding="utf-8").write(json.dumps(d,indent=2,ensure_ascii=True)+"\n"); done+=1
        elif f.endswith(".dsl.semio"):
            new,k=re.subn(r" index=\nentries \[[^\n]*\] \{\n(?:(?!\}\n).*\n)*\}\n","\n",raw); assert k==1,(p,k); open(p,"w",encoding="utf-8").write(new); done+=1
print(done)

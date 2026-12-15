import os,re,sys
since=int(sys.argv[1]) if len(sys.argv)>1 else 0
root=".cache/f/lost";pat=re.compile(r'\bpub(?:\([a-z]+\))? (?:fn|struct|enum|trait|type|const|mod) ([A-Za-z_0-9]+)')
best={}
for d in sorted(os.listdir(root)):
    if not d[:13].isdigit() or int(d[:13])<since: continue
    base=os.path.join(root,d)
    for dp,ds,fs in os.walk(base):
        for f in fs:
            if not f.endswith(".rs"): continue
            rel=os.path.relpath(os.path.join(dp,f),base)
            if not rel.startswith(("🧰️framework","✏️s","🌎️hub")): continue
            best[rel]=(d,os.path.join(dp,f))
rows=[]
for rel,(d,lp) in best.items():
    if not os.path.exists(rel): continue
    try: c=open(rel,encoding="utf-8").read();l=open(lp,encoding="utf-8").read()
    except: continue
    if c==l: continue
    miss=set(pat.findall(l))-set(pat.findall(c))
    if miss and os.path.getmtime(rel)*1000>int(d[:13]): rows.append((rel,d,sorted(miss)))
for r in sorted(rows): print(r[1][:13],r[0],"missing:",",".join(r[2])[:200])
print("candidates",len(rows))

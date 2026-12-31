"""👯️ Each mutation must stand in every list its sisters stand in. Sisters are the mutations of the same domain folder. For every file of the artifact that names at least two sisters (or the only one) in one spelling (module_name, TypeName, camelName, kebab-kind, or the folder path) and not the mutation itself in that spelling, it prints the file. Files inside a mutation's own folder do not count. Reads live, or --stage=<folder> over live. A hint, not a proof: some lists leave a mutation out on purpose; those in which other mutations of the domain are missing too are marked "partial list". Usage, from the checkout root: python3 -I sister-lists.py <artifact folder> [--only=<kebab kind>] [--stage=<folder>]"""
import collections,json,os,re,sys
R=sys.argv[1].rstrip("/");O=next((a[7:] for a in sys.argv if a.startswith("--only=")),None);S=next((a[8:].rstrip("/") for a in sys.argv if a.startswith("--stage=")),None)
new=lambda p:f"{S}/tree/{p}" if S and os.path.isfile(f"{S}/tree/{p}") else p
files={os.path.join(d,f) for d,_,F in os.walk(R) for f in F if f.endswith((".rs",".ts",".tsx",".json",".proto",".graphql",".semio",".toml",".md"))}
if S:files|={os.path.relpath(os.path.join(d,f),S+"/tree") for d,_,F in os.walk(f"{S}/tree/{R}") for f in F}
extra=["🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🔣️mutation-authority.json","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json"]
D={}
for p in files:
    if p.endswith("/🔣️.json") and "/🧬️mutations/" in p:
        try:j=json.load(open(new(p),encoding="utf8"))
        except ValueError:continue
        if isinstance(j,dict) and j.get("semanticKind") and j.get("aggregateVariant"):D[j["semanticKind"]]=(os.path.dirname(p),j["aggregateVariant"])
dom=collections.defaultdict(list)
for k,(d,v) in D.items():dom[os.path.dirname(d)].append(k)
def spell(k):
    d,v=D[k];return {"module":k.replace("-","_"),"type":v,"camel":v[0].lower()+v[1:],"kind":k,"folder":"/".join(d.split("/")[-2:])}
W=re.compile(r"[A-Za-z0-9_]+(?:-[A-Za-z0-9_]+)*");own=[d+"/" for d,_ in D.values()];n=0;P={}
for p in sorted(files)+extra:
    if any(p.startswith(d) for d in own):continue
    t=open(new(p),encoding="utf8",errors="replace").read();w=set(W.findall(t));w|={x for y in w for x in y.split("-")};w|={re.sub(r"(Mutation|Payload)$","",x) for x in w};P[p]=(w,t)
for g,ks in sorted(dom.items()):
    for k in ks:
        if O and k!=O or len(ks)<2:continue
        a=spell(k);sis=[spell(x) for x in ks if x!=k]
        for p,(w,t) in P.items():
            for f in a:
                has=[s for s in sis if (s[f] in w if f!="folder" else s[f] in t)]
                if len(has)>=min(2,len(sis)) and not (a[f] in w if f!="folder" else a[f] in t):n+=1;print(k,"|",f,"| sisters",len(has),"of",len(sis),"" if len(has)==len(sis) else "| partial list","|",p[len(R)+1:] if p.startswith(R) else p[-60:])
print(len(D),"mutations,",len(dom),"domains,",n,"places")

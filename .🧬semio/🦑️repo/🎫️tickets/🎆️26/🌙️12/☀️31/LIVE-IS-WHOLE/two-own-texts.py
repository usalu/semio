"""👥️ Paths of which two or more Macs hold different own, unsent texts, from the copies secured on the hub (own-texts-secured/<mac>/<sum> with <sum>.path); tickets and locks left out. Groups by the Macs and by folder; a copy may be older than what lies there now, and a path secured of one Mac only is no proof that the others have none. Reads the hub only. Usage, from the checkout root: python3 -I two-own-texts.py [<g1-mNN> <g1-mNN>]: the folders of one pair, otherwise all pairs"""
import collections,glob,os,sys
S=os.path.expanduser("~/.local/share/semio/own-texts-secured/");D=collections.defaultdict(dict);want=set(sys.argv[1:])
for m in sorted(os.listdir(S)):
    if not (m.startswith("g1-m") and len(m)==6):continue
    for f in glob.glob(S+m+"/*.path"):
        p=open(f,encoding="utf8").read().split("\n")[0]
        if p.startswith(".🧬semio") or p.endswith("Cargo.lock") or not os.path.isfile(f[:-5]):continue
        D[p].setdefault(m,set()).add(os.path.basename(f)[:-5])
X={p:v for p,v in D.items() if len(v)>1 and not set.intersection(*v.values())};C=collections.Counter(" ".join(v) for v in X.values())
if not want:print(len(X),"paths with different own texts of two or more Macs");[print(f"{n:5} {k}") for k,n in C.most_common()]
else:
    G=collections.Counter("/".join(p.split("/")[:7] if "🧰️" in p else p.split("/")[:5]) for p,v in X.items() if want<=set(v));print(sum(G.values()),"paths of",*sorted(want));[print(f"{n:5} {k}") for k,n in G.most_common(25)]

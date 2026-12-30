import json,glob,os,hashlib,difflib,datetime,collections,sys
m=json.load(open(".cache/f/machine.json")); store=os.path.join(m["storeRoot"],"v1")
def norm(p): return p
keys={"step-geometry":lambda p:"📐️step" in p and p.endswith("📐️geometry/🦀️.rs"),
 "step-writer":lambda p:"📐️step" in p and "✍️writer" in p and p.endswith(".rs"),
 "primitive-curve":lambda p:"primitive-and-curve-constructors" in p and p.endswith(".rs"),
 "transform":lambda p:"🔁️transform" in p and p.endswith("🦀️.rs"),
 "engine-test":lambda p:"📐️brep/⚙️engine" in p and "🧪️tests" in p and p.endswith("🦀️.rs"),
 "geometry-service":lambda p:"📐️geometry-service" in p and p.endswith(".rs"),
 "brep-evaluation":lambda p:"📐️brep/💡️inferences/🧮️evaluation" in p and p.endswith(".rs")}
want={"g1-m16":["step-geometry","step-writer","primitive-curve","transform","engine-test"],"g1-m20":["geometry-service","brep-evaluation"]}
def blob(s):
    try: return open(os.path.join(store,"blobs",s[:2],s),"rb").read().decode("utf8","replace")
    except Exception: return None
ev=collections.defaultdict(list)
for o,ks in want.items():
    for seg in glob.glob(os.path.join(glob.escape(store),"origins",o,"segments","*.jsonl")):
        for line in open(seg,encoding="utf8",errors="replace"):
            if "1,1" and not any(x in line for x in ("step","constructors","transform","engine","geometry-service","evaluation")): continue
            try: e=json.loads(line); p,h=e["path"],e["hlc"]
            except Exception: continue
            if not h.endswith(o): continue
            for k in ks:
                if keys[k](p): ev[(o,k,p)].append((int(h.split("-")[0]),e.get("base"),e.get("sha256")))
t=lambda ms:datetime.datetime.fromtimestamp(ms/1000).strftime("%d %H:%M")
since=datetime.datetime(2026,12,22,15).timestamp()*1000
for (o,k,p),l in sorted(ev.items()):
    l=sorted(x for x in l if x[0]>since)
    if not l: continue
    first_base,last=l[0][1],l[-1][2]
    a,b=blob(first_base) if first_base else "",blob(last) if last else None
    if b is None: print(o,k,"NO BLOB",p[-90:]); continue
    ours=open(p,encoding="utf8").read() if os.path.exists(p) else ""
    have=set(x.strip() for x in ours.split("\n"))
    added=[x[1:] for x in difflib.unified_diff((a or "").split("\n"),b.split("\n"),lineterm="",n=0) if x.startswith("+") and not x.startswith("+++")]
    miss=[x.strip() for x in added if len(x.strip())>3 and x.strip() not in have]
    print("%s %s %s..%s added %d missing %d  %s"%(o,k,t(l[0][0]),t(l[-1][0]),len(added),len(miss),p))
    if miss and "--show" in sys.argv:
        for x in miss: print("     -",x[:330])

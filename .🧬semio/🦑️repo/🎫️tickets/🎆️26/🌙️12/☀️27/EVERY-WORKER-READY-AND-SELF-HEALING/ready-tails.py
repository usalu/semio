import json,sys,glob,os,re
base=os.path.join(os.path.dirname(os.path.abspath(__file__)),"🗑️generated","w")
def load(p):
    t=open(p).read(); i=t.find('{')
    try: return json.JSONDecoder().raw_decode(t[i:])[0]["result"]
    except Exception as e: return None
names=sys.argv[2].split(",") if len(sys.argv)>2 else None; n=int(sys.argv[3]) if len(sys.argv)>3 else 6
for p in sorted(glob.glob(base+"/"+sys.argv[1]+"-log.txt")):
    r=load(p); m=os.path.basename(p)[:3]
    if not r: print("==",m,"unreadable"); continue
    if not names: print("==",m,[(f["name"],round((f['ageMs'] or 0)/60000)) for f in r["files"]]); continue
    for f in r["files"]:
        if any(x in f["name"] for x in names):
            print(f"== {m} {f['name']} age {(f['ageMs'] or 0)/60000:.0f} min")
            for l in (f['tail'] or [])[-n:]: print("   ",re.sub(r"\s+"," ",l)[:420])

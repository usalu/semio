"""♻️ Puts back our own newer edit where the live file is byte-identical to the older head the replica preferred, both from this machine and the kept content written later; lists lines missing from files that moved on."""
import os,json,time,hashlib,sys
R=".cache/f/lost"; me="g1-m10"; sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest()
kept={}
for d in os.listdir(R):
    j=f"{R}/{d}/.lost.json"
    if os.path.isfile(j):
        o=json.load(open(j,encoding="utf8")); f=[x for x in os.listdir(f"{R}/{d}") if x!=".lost.json"]
        if f: kept[o["sha256"]]=f"{R}/{d}/{f[0]}"
seen=set()
for l in open(R+"/stale-writes.jsonl",encoding="utf8"):
    o=json.loads(l); p=o["path"]; k=kept.get(o["loser"]["sha256"])
    if time.time()-o["atMs"]/1000>4*3600 or "/🎫️tickets/" in p or not k or not os.path.isfile(p) or (p,k) in seen: continue
    seen.add((p,k)); live=sha(p)
    if live==o["loser"]["sha256"]: continue
    own=o["head"]["origin"]==o["loser"]["origin"]==me
    if live==o["head"]["sha256"] and own:
        b=open(k,"rb").read(); assert hashlib.sha256(b).hexdigest()==o["loser"]["sha256"]
        if sha(p)==o["head"]["sha256"]: open(p,"wb").write(b); print("restored",p[-120:])
        continue
    a=set(open(p,encoding="utf8").read().splitlines()); gone=[x.strip() for x in open(k,encoding="utf8").read().splitlines() if x.strip() and x not in a]
    if gone: print("\nMOVED ON",len(gone),p[-130:]); [print("   -",x[:230]) for x in gone[:int(sys.argv[1]) if len(sys.argv)>1 else 6]]

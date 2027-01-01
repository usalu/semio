"""🧾️ Which waiting locks a Mac holds with real unsent work, and which only because its lock is an old one: for every edge and package locks-others-need.py names (🗑️generated/locks-wait-full.json of count-waiting-locks.py) asks that Mac whether the manifest behind it is live's. A package live has no manifest of counts as own work. Reads only. Usage, from the checkout root: python3 -I held-by-own-work.py <g1-mNN…>"""
import collections,json,os,re,subprocess,sys
B=os.path.dirname(os.path.abspath(__file__))+"/";J=json.load(open(B+"🗑️generated/locks-wait-full.json"));W=collections.defaultdict(lambda:collections.defaultdict(set))
for w,L in J.items():
    for l in L:
        for part in re.split(r" ; (?=g1-m\d\d:)",l.split("|",2)[-1]):
            m=re.match(r"\s*(g1-m\d\d): (.*)",part,re.S)
            if m:W[m[1]][w]|={y.strip() for y in m[2].split(", ") if y.strip()}
names={x.split(" -> ")[0] if " -> " in x else x.split("package ")[1] for X in W.values() for V in X.values() for x in V if " -> " in x or x.startswith("package ")};man={}
for f in subprocess.run(["git","-c","core.quotepath=off","ls-files","--","*Cargo.toml"],capture_output=True,text=True).stdout.split("\n"):
    if f and "🎫️tickets" not in f and os.path.isfile(f):
        m=re.search(r'^name *= *"([^"]+)"',open(f,encoding="utf8").read(1500),re.M)
        if m and m[1] in names:man[m[1]]=f
out={}
for mac in sys.argv[1:]:
    need={x.split(" -> ")[0] for X in W[mac].values() for x in X if " -> " in x}&set(man);P=sorted({man[n] for n in need});inv={man[n]:n for n in need};own=set();unknown=set()
    for i in range(0,len(P),15):
        part=P[i:i+15];r=subprocess.run([sys.executable,"-I",B+"on-the-machine.py",mac,"/private/tmp/claude-501/s/660433929186/scratchpad/man-"+mac,*part],capture_output=True,text=True,timeout=90).stdout;L=[l for l in r.split("\n") if l.strip()]
        for k,f in enumerate(part):
            l=L[k] if len(L)==len(part) and L[k].endswith(f[-80:]) else "";"= live" in l or (own if "DIFFERS" in l else unknown).add(inv[f])
    real=lambda x:x.startswith("OUTSIDE") or x.startswith("package ") and x.split("package ")[1] not in man or " -> " in x and (x.split(" -> ")[0] in own|unknown or x.split(" -> ")[0] not in man)
    why={w:sorted(x for x in X if real(x)) for w,X in W[mac].items()};held=[w for w in why if why[w]];out[mac]={"own":sorted(own),"unknown":sorted(unknown),"held":{w:why[w] for w in held}}
    print(f"\n{mac}: {len(W[mac])} locks | manifests asked {len(P)}, own {sorted(own)}, unknown {sorted(unknown)}\n   held by own work {len(held)} | only by an old lock {len(W[mac])-len(held)}\n   by what:",collections.Counter(x for w in held for x in why[w]).most_common(9),flush=True)
json.dump(out,open(B+"🗑️generated/locks-held-by-own-work.json","w",encoding="utf8"),ensure_ascii=False);H={m:set(o["held"]) for m,o in out.items()};rest=lambda w:[m for m in W if w in W[m] and (m not in H or w in H[m])]
print("\nlocks without real own work of anybody asked:",[w for w in J if not rest(w)][:40]);print("waits by real holders:",collections.Counter(" ".join(x[3:] for x in sorted(rest(w))) for w in J).most_common(12))

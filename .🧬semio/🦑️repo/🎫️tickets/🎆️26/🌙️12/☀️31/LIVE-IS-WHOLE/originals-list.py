"""📜️ Judges the double files by the coordinating session's rule "the original goes" (1 January 2027, 11:08): (a) the journals show whose it is and its version is the oldest; (c) every other version is secured; (d) nobody has written at the file or in its folder for 30 minutes on a Mac whose text would be replaced; (f) which unsent files on such a Mac, in the folders beside, name something only the substitute has (for data: keys). (b) tests and (e) what a substitute can do more are for a person; for JSON the keys and the size of both are printed as a help. Lands nothing. Writes 🗑️generated/originals.json. Usage, from the checkout root: python3 -I originals-list.py [--code]"""
import sys;"--old" in sys.argv and (sys.argv.remove("--old") or True) or sys.exit("STOPS: this older program does not say when a Mac gives no real answer (too large, left for the next call, no answer). Move it to ask_mac.py first, or run it with --old and read its numbers as at least.")
import glob,hashlib,json,os,subprocess,sys,time
D=os.path.dirname(os.path.abspath(__file__))+"/";O=json.load(open(D+"whose-original.json",encoding="utf8"));S=json.load(open(D+"🗑️generated/secured-versions.json",encoding="utf8"));H=os.path.expanduser("~/.local/share/semio/own-texts-secured/");CODE="--code" in sys.argv;now=time.time();RUN=("m01","m07","m10","m14","m15","m16","m18","m21");out=[]
def ls(m,dirs):
    o={}
    for i in range(0,len(dirs),50):
        for w in json.loads(subprocess.run(["repo","fleet","mesh","call","g1-"+m,"listing","--json","--language=en","--input="+json.dumps({"dirs":dirs[i:i+50]},ensure_ascii=False)],capture_output=True,text=True,timeout=45).stdout)["result"]["rows"]:
            for e in w.get("entries",[]):
                if e[1]!="d":o[w["dir"]+"/"+e[0]]=(e[2],e[3]/1000)
    return o
P=[p for p in O if not os.path.exists(p) and (p.endswith((".json",".tsv",".csv"))!=CODE)];dirs=sorted({os.path.dirname(p) for p in P});L={m:ls(m,dirs) for m in RUN}
text=lambda m,s:open(H+"g1-"+m+"/"+s,encoding="utf8",errors="replace").read() if os.path.isfile(H+"g1-"+m+"/"+s) else None
def keys(x,k=""):
    if isinstance(x,dict):return {q for a,v in x.items() for q in {k+"/"+a}|keys(v,k+"/"+a)}
    if isinstance(x,list):return {q for v in x for q in keys(v,k+"/[]")}
    return set()
for p in P:
    o=O[p]["original on"];d=os.path.dirname(p);have=[m for m in RUN if p in L[m]];why=[];V={m:S.get(m,{}).get(p) for m in have}
    if not o or o not in have:why.append("author not shown")
    elif min(have,key=lambda m:L[m][p][1])!=o:why.append("the original is not the oldest")
    for m in have:
        if not V[m] or abs(V[m][1]-L[m][p][1])>1:why.append(f"{m} not secured as it is now")
        if m!=o and not(V[m] and V.get(o) and V[m][0]==V[o][0] and abs(V[m][1]-L[m][p][1])<=1):
            last=max((t,q) for q,(n,t) in L[m].items() if os.path.dirname(q)==d)
            if now-last[0]<1800 and not(os.path.exists(last[1]) and os.path.getsize(last[1])==L[m][last[1]][0]):why.append(f"{m} writes beside it, {time.strftime('%T',time.localtime(last[0]))}")
            if now-L[m][p][1]<1800:why.append(f"{m} wrote it {time.strftime('%T',time.localtime(L[m][p][1]))}")
    more=""
    if o in have and all(V.values()) and p.endswith(".json"):
        try:
            a=json.loads(text(o,V[o][0]));ka=keys(a);more=f"original {len(text(o,V[o][0]))} bytes, {len(ka)} keys"
            for m in have:
                if m!=o and V[m][0]!=V[o][0]:b=text(m,V[m][0]);kb=keys(json.loads(b));more+=f"; {m} {len(b)} bytes, only there {sorted(kb-ka)[:5]}, lacks {sorted(ka-kb)[:5]}"
        except Exception as x:more="not read "+type(x).__name__
    out.append({"path":p,"original":o,"on":{m:[V[m][0] if V[m] else None,time.strftime("%d. %H:%M:%S",time.localtime(L[m][p][1]))] for m in have},"against":why,"more":more})
json.dump(out,open(D+"🗑️generated/originals.json","w",encoding="utf8"),ensure_ascii=False,indent=0);ok=[x for x in out if not x["against"]];print(time.strftime("%T"),len(out),"files |",len(ok),"pass (a), (c), (d)");[print(x["original"],"replaces",[m for m in x["on"] if m!=x["original"]],x["path"][-78:],"\n     ",x["more"][:420]) for x in ok];print("-- not now");[print(x["path"][-60:],x["against"][:3]) for x in out if x["against"]]

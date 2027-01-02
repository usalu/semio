"""🪦️ For the files of 🗑️generated/deletions.json: which stages name them in "deletes", whether the name of their folder is still used on live in the same artifact, and what lies at their path on the running Macs (size against the last sent text). Reads only. Writes 🗑️generated/deletions-2.json. Usage, from the checkout root: python3 -I who-deleted.py"""
import sys;"--old" in sys.argv and (sys.argv.remove("--old") or True) or sys.exit("STOPS: this older program does not say when a Mac gives no real answer (too large, left for the next call, no answer). Move it to ask_mac.py first, or run it with --old and read its numbers as at least.")
import collections,glob,json,os,subprocess,time
D=os.path.dirname(os.path.abspath(__file__))+"/🗑️generated/";O=json.load(open(D+"deletions.json",encoding="utf8"));S=os.path.expanduser("~/.local/share/semio/");B="/Users/Shared/semio-store/v1/blobs/";W=collections.defaultdict(list);J={}
for e in os.scandir(S):
    f=e.path+"/stage.json"
    if e.is_dir() and os.path.isfile(f):
        try:j=json.load(open(f,encoding="utf8"))
        except ValueError:continue
        d=j.get("deletes") or [];d=d if isinstance(d,list) else list(d)
        for p in d:
            p=p if isinstance(p,str) else p.get("path","")
            if p in O:W[p].append((time.strftime("%d %b %H:%M",time.localtime(os.path.getmtime(f))),e.name))
size=lambda h:next((os.path.getsize(x) for x in glob.glob(B+h[:2]+"/"+h+"*")),None) if h else None
dirs=sorted({os.path.dirname(p) for p in O});M={}
for m in("g1-m01","g1-m07","g1-m10","g1-m14","g1-m15","g1-m16","g1-m18","g1-m21"):
    M[m]={};bad=0
    for i in range(0,len(dirs),30):
        try:
            r=json.loads(subprocess.run(["repo","fleet","mesh","call",m,"listing","--json","--language=en","--input="+json.dumps({"dirs":[d or "." for d in dirs[i:i+30]]},ensure_ascii=False)],capture_output=True,text=True,timeout=40).stdout)
            for w in r["result"]["rows"]:
                for x in w.get("entries",[]):
                    p=os.path.normpath(w["dir"]+"/"+x[0])
                    if p in O:M[m][p]=(x[2],x[3]/1000)
        except Exception:bad+=1
    print(m,"has",len(M[m]),"of",len(O),"| calls without an answer:",bad)
for p,v in O.items():
    z=size(v["sum"]);v.update(stages=sorted(W[p])[-4:],onlive=os.path.isfile(p),macs={m:("same size" if M[m][p][0]==z else "no text to compare" if z is None else "OWN %d against %d"%(M[m][p][0],z))+time.strftime(" %d %b",time.localtime(M[m][p][1])) for m in M if p in M[m]})
json.dump(O,open(D+"deletions-2.json","w",encoding="utf8"),ensure_ascii=False,indent=0)
print("named in deletes of a stage:",sum(bool(v["stages"]) for v in O.values()),"| on live now:",[p for p,v in O.items() if v["onlive"]])
c=collections.Counter(tuple(n for _,n in v["stages"]) for v in O.values());print(*c.most_common(25),sep="\n")
print("OWN:",*[(p[-110:],{m:s for m,s in v["macs"].items() if "OWN" in s}) for p,v in O.items() if any("OWN" in s for s in v["macs"].values())],sep="\n")

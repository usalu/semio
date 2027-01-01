#!/usr/bin/env python3
"""🧺️ left-behind-on-live.py <since YYYY-MM-DD HH:MM> <out.json>: every file that a text on live names and live does not have, with the machine that sent the naming text: the cheap check of the gate (`gateNamedMissingV1`, by way of real-sets.ts) over the newest sent text of every code file since then, against live of now. Reads the journals and live only; asks no machine.
@see real-sets.ts"""
import collections,glob,hashlib,json,os,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));L=os.path.expanduser("~/Documents/semio/");R="/Users/Shared/semio-store/v1/origins/";B="/Users/Shared/semio-store/v1/blobs/"
since=time.mktime(time.strptime(sys.argv[1],"%Y-%m-%d %H:%M"))*1000;last={}
for f in glob.glob(R+"*/segments/*.jsonl"):
    if "/._" in f or os.path.getmtime(f)*1000<since:continue
    for l in open(f,encoding="utf8"):
        try:e=json.loads(l)
        except ValueError:continue
        t,_,o=e["hlc"].split("-",2)
        if int(t)>=since and e["operation"]=="put" and e["path"].endswith((".rs",".ts",".tsx",".mts",".mjs",".toml")) and not e["path"].startswith(".🧬semio/"):last[e["path"]]=max(last.get(e["path"],(0,"")),(int(t),o))
by=collections.defaultdict(list)
for p,(t,o) in last.items():
    try:h=hashlib.sha256(open(L+p,"rb").read()).hexdigest()
    except OSError:continue
    if os.path.isfile(B+h[:2]+"/"+h):by[o].append({"path":p,"sha256":h,"base":None,"operation":"put"})
d=os.path.dirname(os.path.abspath(sys.argv[2]))+"/left-views";os.makedirs(d,exist_ok=True);c=[]
for o,fs in sorted(by.items()):
    for i in range(0,len(fs),60):n=f"{o}-{i}";c.append({"name":n,"sender":o,"set":"0","at":"2027-01-01 00:00:00","mustName":[],"files":fs[i:i+60]});json.dump({x["path"]:None for x in fs[i:i+60]},open(f"{d}/{n}.json","w",encoding="utf8"),ensure_ascii=False)
json.dump({"cases":c},open(d+"/corpus.json","w",encoding="utf8"),ensure_ascii=False)
bun=glob.glob(L+".cache/b/t/m/bun/*/bun")[0];r=subprocess.run(["nice","-n","19",bun,T+"/real-sets.ts",d+"/corpus.json",d,"gate-asks-live-plus-the-set-stage,gate-names-what-is-missing-stage",d+"/found.json"],capture_output=True,text=True)
if not os.path.isfile(d+"/found.json"):print(r.stderr[-600:]);sys.exit(2)
out={}
for s in json.load(open(d+"/found.json",encoding="utf8")):
    for x in s["fresh"]:
        if x["kind"] in("module","member") and not os.path.exists(L+x["path"]):out.setdefault(x["path"],{"path":x["path"],"sender":s["sender"],"kind":x["kind"],"namedBy":x["file"],"line":x["line"]})
json.dump(sorted(out.values(),key=lambda x:(x["sender"],x["path"])),open(sys.argv[2],"w",encoding="utf8"),ensure_ascii=False,indent=1);print(sum(map(len,by.values())),"files sent since then and on live as sent;",len(out),"files named and missing on live now:",dict(collections.Counter(x["sender"] for x in out.values())))

#!/usr/bin/env python3
"""🧩 Lays a check-only stage of several stages for one joint type check: joint-stage.py <number> <stage name>[=<beginning of its sum>]... In the order given: where two change the same file, the later one's text counts, and it is named. Bases are live's present texts. A stage that is live already is judged as it stands. Refuses a stage without a sum, with another sum than named, with deletions, or one whose base is neither live's nor an earlier one's text. Writes joint-types-<number>-sums.json beside the logs."""
import hashlib,json,os,shutil,subprocess,sys
G=os.path.dirname(os.path.abspath(__file__))+"/";S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");k=sys.argv[1];J=S+f"joint-types-{k}-CHECK-ONLY-stage"
sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None
if os.path.lexists(J):sys.exit("exists already: "+J)
text={};sums={};stop=[]
for a in sys.argv[2:]:
    n,_,want=a.partition("=");out=subprocess.run([sys.executable,"-I",G+"stage-sum.py",n],capture_output=True,text=True).stdout.split();d=json.load(open(S+n+"/stage.json"))
    if not out or len(out[0])!=64 or not out[0].startswith(want):stop.append(f"{n}: sum {out[:1]}, wanted {want}");continue
    if d.get("deletes"):stop.append(n+": deletes files")
    for p,b in d["bases"].items():
        before=sha(text[p]) if p in text else None
        if b not in(sha(L+p),before) and sha(S+n+"/tree/"+p)!=sha(L+p):stop.append(f"{n}: base moved: {p[-90:]}")
        if p in text:print("later text counts:",p[-80:],"by",n)
        text[p]=S+n+"/tree/"+p
    sums[n]=out[0][:16]
if stop:sys.exit("NOT LAID\n"+"\n".join(stop))
for p,f in text.items():os.makedirs(os.path.dirname(J+"/tree/"+p),exist_ok=True);shutil.copyfile(f,J+"/tree/"+p)
like=json.load(open(S+"joint-types-3-CHECK-ONLY-stage/stage.json"));json.dump({**like,"id":os.path.basename(J),"title":f"CHECK ONLY, never landed: joint type check {k}","bases":{p:sha(L+p) for p in text},"deletes":[]},open(J+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1);json.dump(sums,open(G+f"🗑️generated/joint-types-{k}-sums.json","w"),indent=1);print(len(text),"files,",len(sums),"stages laid in",os.path.basename(J))

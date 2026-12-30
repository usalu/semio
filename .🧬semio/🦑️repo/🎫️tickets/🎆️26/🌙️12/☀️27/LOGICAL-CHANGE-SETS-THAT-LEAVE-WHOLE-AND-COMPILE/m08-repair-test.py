"""🧪️ m08-repair.py on a made-up store: an old text over a newer one, a deletion, a later edit by somebody else, m08's own next edit, a new file, a text live has not taken yet, a third text on live, a missing text in the store. Usage: python3 -I m08-repair-test.py"""
import hashlib,json,os,subprocess,sys,tempfile
T=tempfile.mkdtemp()+"/";S=T+"v1/";R=T+"live/";sha=lambda t:hashlib.sha256(t.encode()).hexdigest();n=[1_800_000_000_000];seg={}
def put(o,p,t,base=None,live=True,store=True):
    n[0]+=1000;s=sha(t) if t is not None else None;seg.setdefault(o,[]).append({"version":1,"hlc":f"{n[0]}-000000-{o}","operation":"put" if s else "delete","path":p,**({"sha256":s} if s else {}),"base":sha(base) if base else None})
    if s and store:os.makedirs(S+f"blobs/{s[:2]}",exist_ok=True);open(S+f"blobs/{s[:2]}/{s}","w").write(t)
    if live:
        os.makedirs(os.path.dirname(R+p) or R,exist_ok=True)
        if s:open(R+p,"w").write(t)
        elif os.path.exists(R+p):os.remove(R+p)
for p in("a/over.ts","🦑️repo/🔨️modules/tool.ts","a/gone.ts","a/later.ts","a/own.ts","a/slow.ts","a/third.ts"):put("g1-m10",p,"new "+p,store=True)
put("g1-m10","a/lost.ts","lost text",store=False);put("g1-m10","a/side.ts","kept aside",store=False);os.makedirs(T+"side");open(T+"side/"+sha("kept aside"),"w").write("kept aside");start=n[0]+1
put("g1-m08","a/over.ts","old",base="older");put("g1-m08","🦑️repo/🔨️modules/tool.ts","old tool");put("g1-m08","a/gone.ts",None);put("g1-m08","a/later.ts","old");put("g1-m21","a/later.ts","newest",base="old");put("g1-m08","a/own.ts","next",base="new a/own.ts");put("g1-m08","a/fresh.ts","fresh");put("g1-m08","a/slow.ts","old slow",live=False);put("g1-m08","a/third.ts","old third",live=False);open(R+"a/third.ts","w").write("a third");put("g1-m08","a/lost.ts","old lost");put("g1-m08","a/side.ts","old side")
for o,E in seg.items():os.makedirs(S+f"origins/{o}/segments",exist_ok=True);open(S+f"origins/{o}/segments/000000000001.jsonl","w").write("".join(json.dumps(e,ensure_ascii=False,separators=(",",":"))+"\n" for e in E))
json.dump({"rows":[]},open(T+"saved.json","w"));r=subprocess.run([sys.executable,"-I",os.path.join(os.path.dirname(os.path.abspath(__file__)),"m08-repair.py"),str(start),"--write",f"--store={S}",f"--live={R}",f"--out={T}",f"--saved={T}saved.json",f"--side={T}side/"],capture_output=True,text=True);print(r.stdout,r.stderr[-600:]);d=json.load(open(T+"m08-repair-1-stage/stage.json"))["bases"]
assert set(d)=={"a/over.ts","🦑️repo/🔨️modules/tool.ts","a/gone.ts","a/side.ts"},d;assert list(d)[0]=="🦑️repo/🔨️modules/tool.ts";assert d["a/gone.ts"] is None and d["a/over.ts"]==sha("old");assert open(T+"m08-repair-1-stage/tree/a/over.ts").read()=="new a/over.ts";assert set(json.load(open(T+"m08-repair-look.json")))=={"a/fresh.ts","a/third.ts","a/lost.ts"}
for w in("'new file of m08, stays': 1","'somebody wrote later, stays': 1","\"m08's own next edit, stays\": 1","'live still has the right text': 1","'live has a third text, LOOK': 1","'text missing in the store, LOOK': 1"):assert w in r.stdout,w
print("all cases pass")

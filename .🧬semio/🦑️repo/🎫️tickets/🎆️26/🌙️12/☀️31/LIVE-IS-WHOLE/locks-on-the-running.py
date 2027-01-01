"""📏️ Compares the locks of a stage on the Macs whose sync runs with live by size (one listing a Mac), reads only those of another size, and judges them: an old version some journal knows, or an own text with the packages the landing lock lacks. Every Mac without an answer is named and counts as not asked; no answer is never a yes. Usage, from the checkout root: python3 -I locks-on-the-running.py <stage> [g1-mNN…]"""
import base64,glob,hashlib,importlib.util as iu,json,os,subprocess,sys,time
sys.dont_write_bytecode=True;s=iu.spec_from_file_location("m",glob.glob(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL*/mesh_read.py")[0]);R=iu.module_from_spec(s);s.loader.exec_module(R)
T=os.path.expanduser("~/.local/share/semio/")+sys.argv[1]+"/";M=sys.argv[2:] or [f"g1-m{x:02}" for x in (1,7,10,14,15,16,18,21)];P=list(json.load(open(T+"stage.json"))["bases"]);D=sorted({os.path.dirname(p) or "." for p in P});sent=set()
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    for l in open(f,encoding="utf8",errors="replace"):
        if "Cargo.lock" in l:
            try:sent.add(json.loads(l).get("sha256"))
            except ValueError:pass
names=lambda t:{b.split('"')[1]+" "+b.split('"')[3] for b in t.split("[[package]]\n")[1:]};silent=[];bad=0
for m in M:
    have={}
    try:
        for i in range(0,len(D),60):
            r=json.loads(subprocess.run(["repo","fleet","mesh","call",m,"listing","--json","--language=en","--input="+json.dumps({"dirs":D[i:i+60]},ensure_ascii=False)],capture_output=True,text=True,timeout=60).stdout)
            for w in r["result"]["rows"]:
                for e in w.get("entries",[]):
                    if e[0]=="Cargo.lock":have[("" if w["dir"]=="." else w["dir"]+"/")+"Cargo.lock"]=e[2]
    except Exception as x:silent.append(m);print(m,"NO ANSWER",str(x)[:60],flush=True);continue
    root=[p for p in P if "/" not in p and p not in have];other=root+[p for p in P if p in have and have[p]!=os.path.getsize(p)];print(m,len(have),"of",len(P),"there |",len(other)-len(root),"of another size","| root files read singly: "+" ".join(root) if root else "",flush=True)
    for i in range(0,len(other),3):
        r=R.read(m,other[i:i+3],timeout=30)
        for p in other[i:i+3]:
            x=(r or {}).get(p) or {}
            if "base64" not in x:bad+=1;print("   NOT KNOWN",x.get("error") or "no answer",p);continue
            t=base64.b64decode(x["base64"]);h=hashlib.sha256(t).hexdigest()
            if h in sent:print("   old version, sent before",h[:8],p);continue
            own=sorted(names(t.decode())-names(open(T+"tree/"+p,encoding="utf8").read()));bad+=1;print("   OWN TEXT",h[:8],p,"| packages the landing lock lacks:",own[:6])
print(time.strftime("%T"),"silent:",silent or "nobody","|","somebody holds an own text or is not known:" if bad else "no own text by size on those who answered;",bad);sys.exit(1 if bad or silent else 0)

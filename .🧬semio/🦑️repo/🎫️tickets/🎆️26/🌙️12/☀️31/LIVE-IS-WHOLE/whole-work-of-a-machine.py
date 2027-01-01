"""🧳️ One machine's whole own work below a folder as a check-only stage: every file there that live lacks or has otherwise, except, where live has the file otherwise, texts that live or git has ever had at that path (those are only older). Reads the machine, writes only the stage, which must never land. Only with the named yes of the coordinating session for exactly this folder and machine. Usage, from the checkout root: python3 -I whole-work-of-a-machine.py <machine> <folder> <…-CHECK-ONLY-stage>"""
import base64,glob,hashlib,importlib.util as iu,json,os,re,shutil,subprocess,sys,time
sys.dont_write_bytecode=True
def mod(n,p):s=iu.spec_from_file_location(n,p);m=iu.module_from_spec(s);s.loader.exec_module(m);return m
C=glob.glob(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL*")[0];R=mod("r",C+"/mesh_read.py");M,F,N=sys.argv[1:4];"CHECK-ONLY" in N or sys.exit("only for a check-only stage");S=os.path.expanduser("~/.local/share/semio/")+N;sha=lambda b:hashlib.sha256(b).hexdigest();say=lambda *a:print(time.strftime("%T"),*a,flush=True)
def differs(f):
    """📂️ The paths below a folder that the machine has otherwise than live, folder by folder where it is too large for one answer."""
    r=subprocess.run(["nice",sys.executable,"-I",C+"/crate-state.py",M,f],capture_output=True,text=True,timeout=400);t=r.stdout
    if "files there" in t:return [f+"/"+m[1].strip() for m in re.finditer(r"(?m)^\d\d:\d\d:\d\d (?:DIFFERS|ONLY THERE)\s+[0-9a-f]{8} (.+)$",t)]
    return [x for d in sorted(os.listdir(f)) if os.path.isdir(f+"/"+d) for x in differs(f+"/"+d)]
if len(sys.argv)>4:P=[l.strip() for l in open(sys.argv[4],encoding="utf8") if l.strip()]
else:P=differs(F)
say(len(P),"paths differ or are only there")
git=set(subprocess.run(["git","rev-list","--objects","--all","--",F],capture_output=True,text=True).stdout.split());carried={}
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    for l in open(f,encoding="utf8",errors="replace"):
        if F in l:
            q=json.loads(l)
            if q.get("sha256"):carried.setdefault(q["path"],{})[q["sha256"]]=max(carried.get(q["path"],{}).get(q["sha256"],0),int(q["hlc"].split("-")[0])/1000)
shutil.rmtree(S,ignore_errors=True);B={};old=[];lost=[];both=[];n=0
for i in range(0,len(P),20):
    r=R.read(M,P[i:i+20],timeout=90) or {}
    for p in P[i:i+20]:
        x=r.get(p) or {}
        if "base64" not in x:lost.append((p,x.get("error","no row")));continue
        b=base64.b64decode(x["base64"]);h=sha(b);live=sha(open(p,"rb").read()) if os.path.isfile(p) else None
        if h==live:continue
        if live and (h in carried.get(p,{}) or hashlib.sha1(b"blob %d\0"%len(b)+b).hexdigest() in git):old.append(p);continue
        d=S+"/tree/"+p;os.makedirs(os.path.dirname(d),exist_ok=True);open(d,"wb").write(b);B[p]=live
        last=max(carried.get(p,{0:0}).values())
        if live and last>x.get("mtimeMs",0)/1000:both.append(p)
json.dump({"version":1,"id":N[:-6],"lane":"agent","title":"check only","after":[],"deletes":[],"bases":B},open(S+"/stage.json","w"),ensure_ascii=False)
json.dump({"both":both,"old":old,"lost":lost},open(S+"/judged.json","w"),ensure_ascii=False,indent=1)
say(len(B),"own texts in the stage,",sum(v is None for v in B.values()),"new,",sum(v is not None for v in B.values()),"over live;",len(both),"where live is the younger;",len(old),"only older, left out;",len(lost),"not read",lost[:4])

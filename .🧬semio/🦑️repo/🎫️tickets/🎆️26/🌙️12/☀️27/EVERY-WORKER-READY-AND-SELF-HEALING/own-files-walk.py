"""🗺️ Lists every file of one Mac's worktree with size and time through the mesh verb `listing` (names only, nothing is written there), gently: one question at a time, a pause after each. Before every question it looks at the Mac's published records: below 10 GiB free, with any request waiting there, or with records older than 5 minutes it waits, and gives up after 60 minutes of waiting. Skips `.git`, `.cache`, `node_modules`, `target` and `🗑️generated` and counts them. Resumes from its own state file. A Mac whose record of waiting requests is missing or older than 5 minutes is asked only below a load of 4; --load=4 always goes by the load. --wait=<minutes> is how long it waits for a calm moment. Usage: own-files-walk.py <g1-m11> <free GiB> [--dirs=300] [--pause=2] [--load=4] [--wait=60]"""
import json,os,subprocess,sys,time
os.nice(max(0,min(19,19)-os.nice(0)) if os.nice(0)<19 else 0);A=[a for a in sys.argv[1:] if not a.startswith("--")];m,low=A[0],float(A[1]);opt=lambda n,d:next((float(a.split("=")[1]) for a in sys.argv if a.startswith("--"+n+"=")),d)
N,PAUSE=int(opt("dirs",300)),opt("pause",2);R="/Users/ueli/Documents/semio";O="/Users/Shared/semio-store/v1/origins/"+m+"/";B=os.path.expanduser("~/.local/share/semio/"+m+"-walk");SKIP={".git",".cache","node_modules","target","🗑️generated"}
LOAD=opt("load",0)
def waiting():
    if LOAD:return 0 if json.load(open(O+"host.json"))["cpu"]["load"][0]<LOAD else -1
    try:w=json.load(open(O+"waiters.json"))
    except FileNotFoundError:w={"atMs":0}
    return w["count"] if time.time()-w["atMs"]/1000<300 else 0 if json.load(open(O+"host.json"))["cpu"]["load"][0]<4 else -1
def calm():
    t=time.time()
    while True:
        try:
            h=json.load(open(O+"host.json"));free=h["disk"]["freeBytes"]/2**30;age=time.time()-h["atMs"]/1000;w=waiting()
            if free>=low and age<300 and w==0:return True
            why=f"free {free:.1f}, record {age:.0f} s old, waiting {w}"
        except(OSError,ValueError,KeyError) as e:why=repr(e)
        print(time.strftime("%T"),"waits:",why,flush=True)
        if time.time()-t>60*opt("wait",60):return False
        time.sleep(60)
def ask(dirs):
    q=subprocess.run(["repo","fleet","mesh","call",m,"listing","--json","--language=en","--input="+json.dumps({"dirs":dirs},ensure_ascii=False)],cwd=R,capture_output=True,timeout=180).stdout.decode()
    i=q.find('{"ok"');d=json.JSONDecoder().raw_decode(q[i:])[0];return d["result"]
try:S=json.load(open(B+"-state.json"))
except(OSError,ValueError):S={"todo":[""],"done":0,"files":0,"bytes":0,"skipped":[],"links":0,"errors":[],"started":time.time()};open(B+".jsonl","w").close()
bad=0;last=0
while S["todo"]:
    if not calm():print("GAVE UP waiting; resume later");break
    part=S["todo"][:N]
    try:r=ask(part)
    except Exception as e:
        bad+=1;print(time.strftime("%T"),"no answer",repr(e)[:160],flush=True)
        if bad>=5:print("FIVE TIMES no answer, stopped");break
        time.sleep(20*bad);N=max(20,N//2);continue
    bad=0;got={x["dir"] for x in r["rows"]};lost=[d for d in part if d not in got and d not in r["rest"]];add=[]
    with open(B+".jsonl","a",encoding="utf8") as out:
        for x in r["rows"]:
            if x["dir"] not in part:S["errors"].append([x["dir"],"name damaged"]);continue
            if "error" in x:S["errors"].append([x["dir"],x["error"]]);continue
            S["done"]+=1
            for n,k,size,ms in x["entries"]:
                p=(x["dir"]+"/" if x["dir"] else "")+n
                if "\ufffd" in n:S["errors"].append([p,"name damaged"]);continue
                if k=="d":(S["skipped"] if n in SKIP else add).append(p)
                elif k=="f":S["files"]+=1;S["bytes"]+=size;out.write(json.dumps([p,size,ms],ensure_ascii=False)+"\n")
                else:S["links"]+=1
    S["errors"]+=[[d,"not answered"] for d in r.get("truncated",[])+lost];S["todo"]=r["rest"]+add+S["todo"][len(part):]
    t=B+"-state.json.new";json.dump(S,open(t,"w"),ensure_ascii=False);os.replace(t,B+"-state.json")
    if time.time()-last>60:last=time.time();print(time.strftime("%T"),"folders",S["done"],"left",len(S["todo"]),"files",S["files"],"GiB",round(S["bytes"]/2**30,2),"errors",len(S["errors"]),flush=True)
    time.sleep(PAUSE)
print(time.strftime("%T"),"END" if not S["todo"] else "NOT FINISHED","folders",S["done"],"left",len(S["todo"]),"files",S["files"],"GiB",round(S["bytes"]/2**30,2),"skipped folders",len(S["skipped"]),"links",S["links"],"errors",len(S["errors"]))

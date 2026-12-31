"""📬️ Asks every worker, through its own signed read, whether the files of a stage have arrived there, and compares them with the text of the stage. Read only; without names it asks every worker whose record is younger than ten minutes. Usage, from the checkout root on the hub: python3 -I arrived.py <stage> [<worker>...]; exit 0 when all have all of them."""
import hashlib,json,os,subprocess,sys,time
from concurrent.futures import ThreadPoolExecutor
S=os.path.expanduser("~/.local/share/semio/")+sys.argv[1]+"/";j=json.load(open(S+"stage.json"));want={}
for p in j["bases"]:want[p]=hashlib.sha256(open(S+"tree/"+p,"rb").read()).hexdigest()
B="/Users/Shared/semio-store/v1/origins/"
def awake(o):
    try:return time.time()-json.load(open(B+o+"/sidecar-code.json"))["atMs"]/1000<600
    except (OSError,ValueError,KeyError):return False
workers=sys.argv[2:] or sorted(o for o in os.listdir(B) if o.startswith("g1-m") and awake(o))
def ask(w):
    try:r=subprocess.run(["repo","--language=en","fleet","mesh","call",w,"read","--input="+json.dumps({"paths":list(want)},ensure_ascii=False)],capture_output=True,text=True,timeout=90,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"})
    except subprocess.TimeoutExpired:return w,None,"no answer in 90 s"
    t=r.stdout+r.stderr
    try:
        rows=json.JSONDecoder().raw_decode(t[t.index("{"):])[0];rows=rows.get("result",rows)["rows"];has={x["path"]:x.get("sha256") for x in rows}
    except (ValueError,KeyError,TypeError):return w,None,t.strip().split("\n")[-1][:140]
    return w,[p for p in want if has.get(p)!=want[p]],""
bad=0
with ThreadPoolExecutor(3) as pool:
    for w,missing,why in pool.map(ask,workers):
        if missing is None:bad+=1;print(w,"NOT ASKED:",why)
        elif missing:bad+=1;print(w,len(want)-len(missing),"of",len(want),"| missing or other:",[p.split("/")[-2]+"/"+p.split("/")[-1] for p in missing][:4])
        else:print(w,"all",len(want))
print("ALL" if not bad else f"{bad} of {len(workers)} not there");sys.exit(1 if bad else 0)

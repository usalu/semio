"""Waits in the store for the next finished clean-up of some workers and then fetches their log at once (gate verb `log`, read-only) for the lines that name folders the cache ledger does not know. Runs until `STOP-LEDGER-WATCH` exists in the generated folder. Arguments: workers."""
import glob,json,os,re,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__))+"/🗑️generated/";O="/Users/Shared/semio-store/v1/origins/";os.chdir("/Users/ueli/Documents/semio");os.environ["SEMIO_REPO_SELF_REINSTALL"]="off";seen={}
def runs(m):
    r={}
    for f in glob.glob(O+m+"/collect-result-*.json"):
        try: x=json.load(open(f))["result"]
        except Exception: continue
        if x.get("state")=="done": r[x["id"]]=x
    return r
for m in sys.argv[1:]: seen[m]=set(runs(m))
print(time.strftime("%T"),"ledger watch",*sys.argv[1:],flush=True)
while not os.path.exists(T+"STOP-LEDGER-WATCH"):
    for m in sys.argv[1:]:
        R=runs(m);n=[i for i in R if i not in seen[m]]
        if not n: continue
        seen[m]|=set(n);x=R[n[-1]];K=[str(k.get("path")) for c in x.get("classes",[]) for k in c.get("keptItems") or []];L=[]
        try:
            o=subprocess.run(["lockf","-k","/private/tmp/claude-501/s/520699792670/scratchpad/mesh.lock","repo","fleet","mesh","call",m,"log","--json","--language=en"],capture_output=True,timeout=300).stdout.decode(errors="replace");L=[l for f in json.JSONDecoder().raw_decode(o[o.index('{"ok"'):])[0]["result"]["files"] if "build-agent" in f["name"] for l in f.get("tail") or []]
        except Exception as e: print(time.strftime("%T"),m,"log",type(e).__name__,flush=True)
        H=list(dict.fromkeys(l for l in L+K if re.search("Not in the cache ledger",l)));print(time.strftime("%T"),"LEDGER",m,"clean-up of",time.strftime("%T",time.localtime(x["startedAtMs"]/1000)),"freed",round((x.get("bytes") or 0)/1e9,2),"GB; lines",len(H),*["\n   LEDGER "+l[:420] for l in H[:12]],flush=True)
    time.sleep(15)

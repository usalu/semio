import json,subprocess,sys,os
mesh=os.path.expanduser("~/Library/Application Support/semio/fleet/mesh/mesh.mjs")
def call(m,verb):
    r=subprocess.run(["node",mesh,"call",m,verb],capture_output=True,text=True,timeout=300)
    try: return json.loads(r.stdout.strip().splitlines()[-1])
    except Exception: return {"ok":False,"raw":(r.stdout+r.stderr)[-300:]}
def snap(m):
    a=call(m,"status")
    if not a.get("ok"): return {"m":m,"err":a.get("raw") or str(a)[:200]}
    r=a["result"];b=r.get("boot",{});s=b.get("state",{});d=b.get("daemon",{});f=b.get("facts",{}) or {}
    return {"m":m,"bootVersion":r.get("bootVersion"),"replicaPid":r.get("replicaPid"),"phase":s.get("phase"),"daemon":d,"resync":f.get("resync"),"beat":(f.get("beat") or {}).get("phase")}
if __name__=="__main__":
    out={}
    for m in sys.argv[2:]:
        out[m]=snap(m) if sys.argv[1]=="status" else {"gate":call(m,sys.argv[1])}
    print(json.dumps(out,ensure_ascii=False,indent=1))

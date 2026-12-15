"""WRV round 9: post-landing census of flight 86 (read-only except the m08 sync-on call). python3 -I post-landing.py [sync-on]"""
import glob,hashlib,json,os,subprocess,sys,time
STORE="/Users/Shared/semio-store";T=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
MESH=os.path.expanduser("~/Library/Application Support/semio/fleet/mesh/mesh.mjs")
def proof(m): return hashlib.sha256("\0".join(["promotion/v1",m["target"],m["sha256"],m["sourceDigest"] or "",m["flight"],str(m["promotedAtMs"])]).encode()).hexdigest()
print("== 1 promote lines")
for f in sorted(glob.glob(T+"/*86*.status")+glob.glob(T+"/*fly86*.status")):
    for l in open(f,encoding="utf-8",errors="replace"):
        if "PROMOTE" in l or "END" in l: print(os.path.basename(f),l.strip())
print("== 1 markers")
want=None
for target in sorted(glob.glob(STORE+"/v1/native/*")):
    dirs=sorted(d for d in glob.glob(target+"/*") if not os.path.basename(d).startswith("."))
    if not dirs: continue
    newest=dirs[-1];rec=json.load(open(newest+"/native.json"))
    try: m=json.load(open(newest+"/promoted.json"));ok=m["proof"]==proof(m) and m["sha256"]==rec["sha256"]
    except Exception as e: m=None;ok=False
    print(os.path.basename(target),os.path.basename(newest),"promoted" if ok else "NOT PROMOTED",(m or {}).get("flight"))
    if os.path.basename(target)=="darwin-aarch64" and ok: want=rec["sourceDigest"]
print("expected daemonDigest (promoted darwin-aarch64 sourceDigest):",want and want[:12])
print("== 2 adoption")
now=time.time()
for p in sorted(glob.glob(STORE+"/v1/origins/*/attest.json")):
    o=p.split("/")[-2]
    try: a=json.load(open(p))
    except Exception as e: print(o,"unreadable",e);continue
    d=a.get("daemonDigest","")
    flag="OK" if want and d==want else "NOT-ADOPTED"
    print(o,d[:12],"age",int(now-a["wallMs"]/1000),"s","incoming",a.get("queue",{}).get("incoming"),"sync",a.get("sync"),flag)
if "sync-on" in sys.argv:
    print("== 3 m08 sync-on")
    r=subprocess.run(["node",MESH,"call","g1-m08","sync-on"],capture_output=True,text=True,timeout=120)
    print(r.stdout[:400],r.stderr[:200])

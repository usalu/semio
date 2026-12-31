"""🛬️ Lands pack-json's whole set and its three locks in one go, only when every condition of the coordinating session (31 December 2026, 20:56) holds at this minute. Usage: python3 -u -I land-pack-json.py <sum of the set> <sum of the locks> <name of the locks stage> [--write]"""
import datetime,hashlib,json,os,subprocess,sys,time
import importlib.util as u
T=os.path.dirname(os.path.abspath(__file__))+"/";L=T.split(".🧬semio/")[0];H=os.path.expanduser("~/.local/share/semio/");A=L+".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py";s=u.spec_from_file_location("m",T+"mesh_read.py");M=u.module_from_spec(s);s.loader.exec_module(M)
B="🧰️framework/🔨️modules/🎒️pack/🔤️json/";W=B+"📥️decode/🫳️borrowed/🎟️paid-window/";N="pack-json-nine-levels-stage";K=sys.argv[3];sha=lambda f:hashlib.sha256(open(f,"rb").read()).hexdigest()
def no(*w):print(time.strftime("%T"),"NOTHING LANDED:",*w,flush=True);sys.exit(1)
def ran(*a):r=subprocess.run([sys.executable,"-I",*a],cwd=L,capture_output=True,text=True);return r.returncode,r.stdout+r.stderr
for n,h in((N,sys.argv[1]),(K,sys.argv[2])):
    o=ran(T+"../FAST-LANDINGS-AND-TESTS/stage-sum.py",n)[1]
    if len(h)<12 or not o.startswith(h):no("another sum than the one compiled:",n,o[:80])
if datetime.datetime.now()<datetime.datetime(2026,12,31,21,11):no("the 15 minutes for g1-m20's author are not over")
AUTHOR={B+"🧮️parser-and-grammar-cursor/🦀️.rs":"099923e4",B+"🧱️core/🦀️.rs":"c984dbab"};X=json.load(open(H+N+"/stage.json",encoding="utf8"))["bases"]
r=M.read("g1-m15",sorted(p for p in X if p.startswith(B)),90,25) or no("g1-m15 did not answer")
for p in(p for p in X if p.startswith(B)):
    if not str(r[p].get("sha256")).startswith(AUTHOR.get(p) or sha(H+N+"/tree/"+p)):no("g1-m15 has written again:",p[len(B):])
Q={W+"🧭️token/🦀️.rs":"7069a04cf950",W+"🧳️receiver/🦀️.rs":"ec136cd7890f",B+"🦀️.rs":"8ae8439bb0d1"};r=M.read("g1-m20",sorted(Q),90,5) or no("g1-m20 did not answer")
for p,h in Q.items():
    if not str(r[p].get("sha256")).startswith(h):no("g1-m20 has another text than the one secured:",p[len(B):])
    if time.time()-r[p]["mtimeMs"]/1000<600:no("g1-m20 is not quiet for ten minutes:",p[len(B):])
print(time.strftime("%T"),"g1-m15 and g1-m20 as expected",flush=True)
for n in(N,K):
    c,o=ran(A,n);print(n,"dry run, exit",c,"|",*[l[:230] for l in o.splitlines() if l.startswith(("OWN TEXT","STOP","no standing"))],sep="\n   ",flush=True)
    if c and n==N:no("the landing checks refuse the set")
    if c and "pack-json-nine-levels" not in o:no("the landing checks refuse the locks",o[-500:])
if "--write" not in sys.argv:print("looked only: no --write");sys.exit(0)
for n in(N,K):
    c,o=ran(A,n,"--write");D=json.load(open(H+n+"/stage.json",encoding="utf8"))["bases"];ok=sum(os.path.isfile(L+p) and sha(L+p)==sha(H+n+"/tree/"+p) for p in D);print(time.strftime("%T"),"LANDED" if ok==len(D) else "NOT WHOLE",n,ok,"of",len(D),"" if ok==len(D) else o[-900:],flush=True)
    if ok<len(D):sys.exit(3)

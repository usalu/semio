"""🛬️ Lands one hub-without-old-norm-<n>-stage under the main session's standing word (30 December): that name, exactly one file, no delete, base = live, and `verdict` says "way back" once more right before the write. Anything else ends with a refusal.
Usage: python3 -I old-norm-land.py <hub-without-old-norm-5-stage> [--write]"""
import json,os,re,subprocess,sys
C=os.path.dirname(os.path.abspath(__file__));argv,sys.argv=sys.argv,["x","--none"];ns={"__name__":"guard"};src=open(C+"/old-norm-guard.py",encoding="utf8").read();exec(src[:src.index('if "--test" in sys.argv')],ns);sys.argv=argv
n=argv[1];P,R,L,sha=ns["P"],ns["R"],ns["L"],ns["sha"];D=L+n;T=os.path.join(C,"..","..","☀️17","SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE","apply-stage.py")
def check():
    assert re.fullmatch(r"hub-without-old-norm-\d+-stage",n),"name";j=json.load(open(D+"/stage.json"));F=[os.path.relpath(os.path.join(r,x),D+"/tree") for r,_,f in os.walk(D+"/tree") for x in f]
    assert F==[P] and list(j["bases"])==[P] and not j["deletes"],"not exactly the one file"
    live=open(R+P,"rb").read();assert j["bases"][P]==sha(live),"live moved on";v=ns["verdict"](live.decode(),open(D+"/tree/"+P,"rb").read().decode(),lambda m:os.path.exists(R+"🌎️hub/"+m+"/Cargo.toml"));assert v=="way back",v
check();x=subprocess.run([sys.executable,"-I",T,n],cwd=R,capture_output=True,text=True);print(x.stdout[-600:],x.stderr[-300:])
if "--write" in argv and x.returncode==0:check();x=subprocess.run([sys.executable,"-I",T,n,"--write"],cwd=R,capture_output=True,text=True);print(x.stdout[-900:],x.stderr[-300:])
sys.exit(x.returncode)

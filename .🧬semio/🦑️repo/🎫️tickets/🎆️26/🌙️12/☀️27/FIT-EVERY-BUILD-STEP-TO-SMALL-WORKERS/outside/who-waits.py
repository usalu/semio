"""🔬️ Which programs a waiting call is made of, in a capacity folder of its own that a holder keeps full: who-waits.py <seconds> <command words…>, from the checkout root. Ends the call by Ctrl-C before it gets room, so nothing is built."""
import ctypes,glob,json,os,signal,subprocess,sys,tempfile,time
lib=ctypes.CDLL("/usr/lib/libproc.dylib");R=os.getcwd();BUN=sorted(glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun")))[0];q=lambda p:json.dumps("file://"+R+"/"+p,ensure_ascii=False)
def foot(p):
    b=(ctypes.c_uint64*64)();return b[9]/1048576 if lib.proc_pid_rusage(p,4,ctypes.byref(b))==0 else 0
env={**{k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_")},"SEMIO_LANGUAGE":"en"};d=tempfile.mkdtemp(prefix="who-",dir="/private/tmp/sg");c=d+"/capacity"
src=open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"real-call.py"),encoding="utf8").read();i=src.index('open(d+"/holder.ts"');exec(src[i:src.index("\nh=subprocess",i)])
h=subprocess.Popen([BUN,d+"/holder.ts"],env=env,stdin=subprocess.PIPE,stdout=subprocess.PIPE);assert h.stdout.read(4)==b"held"
out=open(d+"/out.txt","w");p=subprocess.Popen(sys.argv[2:],env={**env,"SEMIO_HOST_CAPACITY_DIRECTORY":c},stdin=subprocess.DEVNULL,stdout=out,stderr=out,start_new_session=True);time.sleep(float(sys.argv[1]))
rows={};mine={p.pid}
for l in subprocess.run(["ps","-axww","-o","pid=,ppid=,command="],capture_output=True,text=True,errors="replace",env={**os.environ,"LC_CTYPE":"UTF-8"}).stdout.splitlines():
    a=l.split(None,2)
    if len(a)==3:rows[int(a[0])]=(int(a[1]),a[2])
new=True
while new:
    new={k for k,v in rows.items() if v[0] in mine}-mine;mine|=new
asks={json.load(open(x))["pid"]:json.load(open(x))["request"] for x in glob.glob(c+"/queue/*.json")}
for k in sorted(mine):
    if k in rows:print(k,"<",rows[k][0],f"{foot(k):.0f} MB","ASKS "+str({x:asks[k].get(x) for x in("operation","label","fixedMegabytes")}) if k in asks else "",rows[k][1][-150:])
print("sum",round(sum(foot(k) for k in mine)),"MB")
try:os.killpg(p.pid,signal.SIGINT)
except ProcessLookupError:pass
try:p.wait(25)
except subprocess.TimeoutExpired:os.killpg(p.pid,signal.SIGKILL)
h.stdin.close();h.wait(20);print("\n".join(l[:200] for l in open(d+"/out.txt",errors="replace").read().splitlines() if "[capacity]" in l)[:900] or "last words: "+open(d+"/out.txt",errors="replace").read()[-700:])

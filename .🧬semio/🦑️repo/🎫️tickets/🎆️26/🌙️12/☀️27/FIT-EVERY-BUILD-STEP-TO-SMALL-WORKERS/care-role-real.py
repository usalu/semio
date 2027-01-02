"""🩹️ A real care role: the real launcher from a real sealed copy, private home, checkout, store and capacity folder; the guard only observes. Ends only what it started, by the numbers it printed."""
import glob,hashlib,json,os,shutil,signal,subprocess,tempfile,time
SRC=os.path.expanduser("~/.local/share/semio/bounded-mirrors/care-1/files/");BUN=sorted(glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun")))[0]
S="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/"
d=tempfile.mkdtemp(prefix="care-",dir="/private/tmp/sg");copy=d+"/code/abc";subprocess.run(["cp","-Rc",SRC.rstrip("/"),d+"/f0"],check=True);os.makedirs(copy);os.rename(d+"/f0",copy+"/files")
rows=[]
for a,ds,fs in os.walk(copy+"/files"):
    for n in fs:
        p=os.path.join(a,n);b=open(p,"rb").read();rows.append({"path":os.path.relpath(p,copy+"/files"),"bytes":len(b),"sha256":hashlib.sha256(b).hexdigest(),"executable":bool(os.stat(p).st_mode&0o111)})
json.dump({"version":1,"digest":hashlib.sha256(json.dumps(rows).encode()).hexdigest(),"createdMs":int(time.time()*1000),"moduleRoot":"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree","files":rows},open(copy+"/sealed.json","w"))
root,home,store,cap=d+"/mac",d+"/home",d+"/store",d+"/cap"
for x in(root+"/.cache/f/lost",home,store+"/v1/origins",cap+"/warden",d+"/tmp"):os.makedirs(x)
open(cap+"/warden/mode","w").write("observe")
def put(p,t):os.makedirs(os.path.dirname(p),exist_ok=True);open(p,"w").write(t)
put(root+"/"+S+"🟦️.ts","this is a half written file {{{");put(root+"/package.json","{ half");put(root+"/.cache/f/lost/unsent.ts","unsent");put(root+"/.cache/scratch/mine.ts","mine");put(root+"/src/own.ts","own")
put(root+"/.cache/f/machine.json",json.dumps({"version":1,"originId":"g1-m99","groupId":"g1","storeRoot":store}))
SW=root+"/.cache/f/sync.json";put(SW,json.dumps({"version":1,"enabled":False,"intent":"deliberate"}))
def listing():
    o={}
    for a,ds,fs in os.walk(root):
        for n in fs:
            p=os.path.join(a,n);o[os.path.relpath(p,root)]=hashlib.sha256(open(p,"rb").read()).hexdigest()[:10]
    return o
env={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_")};env.update(HOME=home,TMPDIR=d+"/tmp",SEMIO_HOST_CAPACITY_DIRECTORY=cap,SEMIO_FLEET_ROOT=root,SEMIO_FLEET_ORIGIN="g1-m99",SEMIO_FLEET_GROUP="g1",SEMIO_FLEET_STORE_ROOT=store,SEMIO_FLEET_SIDECAR="care",SEMIO_FLEET_SIDECAR_RECORD=root+"/.cache/f/sidecars/care.json",LANG="en_US.UTF-8",SEMIO_REPO_SELF_REINSTALL="off")
log=d+"/log.txt"
def start(entry,role="care"):
    return subprocess.Popen([BUN,entry,role],cwd=root,env=env,stdin=subprocess.DEVNULL,stdout=open(log,"a"),stderr=subprocess.STDOUT,start_new_session=True)
def J(p):
    try:return json.load(open(p))
    except(OSError,ValueError):return None
def table():return [l.split(None,3) for l in subprocess.run(["ps","-axo","pid=,ppid=,rss=,command="],capture_output=True,text=True,errors="replace",env={**os.environ,"LC_CTYPE":"UTF-8"}).stdout.splitlines()]
def until(f,s):
    t=time.time()
    while time.time()-t<s:
        v=f()
        if v:return v,round(time.time()-t,1)
        time.sleep(.2)
    return None,s
E1=copy+"/files/"+S+"🟦️.ts";own=store+"/v1/origins/g1-m99/";G=lambda:(J(cap+"/warden/state.json") or {})
before=listing()
p=start(E1,"nobody");print("1 unknown role: status",p.wait(60))
p=start(root+"/"+S+"🟦️.ts");print("2 broken checkout file started directly: status",p.wait(60),"(so the checkout could not have helped)")
L=start(E1);mem=lambda:(lambda m:m if m and "absent" not in m and time.time()*1000-m["atMs"]<15000 else None)(J(own+"memory.json"))
m,t=until(mem,90);print("3 care from the sealed copy: record of the guard after",t,"s, guard pid",m and m["pid"],"mode",m and m["mode"],flush=True)
kids=[r for r in table() if r[1]==str(L.pid)];print("  launcher",L.pid,"role",[(r[0],r[2]+" KB") for r in kids])
time.sleep(20);g1=G().get("pid");cmd=[r for r in table() if r[0]==str(g1)];print("4 guard to be ended:",cmd[0][:3] if cmd else None,(cmd[0][3][-60:] if cmd else ""),"from the copy",bool(cmd) and d in cmd[0][3])
if cmd and d in cmd[0][3]:os.kill(g1,signal.SIGKILL)
v,t=until(lambda:G().get("pid") not in(None,g1) and G()["pid"],90);print("  a new guard",v,"after",t,"s",flush=True)
k=int(kids[0][0]);os.kill(k,signal.SIGKILL);v,t=until(lambda:[r[0] for r in table() if r[1]==str(L.pid) and r[0]!=str(k)],60);print("5 role ended hard, a new one",v,"after",t,"s")
time.sleep(25);print("  record age",round(time.time()-J(own+"memory.json")["atMs"]/1000,1),"s; role KB",[r[2] for r in table() if r[1]==str(L.pid)])
after=listing();print("6 checkout: changed",[x for x in before if after.get(x)!=before[x]],"new",sorted(x for x in after if x not in before));print("  published",sorted(os.listdir(own)))
os.unlink(SW);v,t=until(lambda:not[r for r in table() if r[1]==str(L.pid)],60);print("7 sync switched on: role gone after",t,"s; launcher still there",L.poll() is None)
put(SW,json.dumps({"version":1,"enabled":False}));v,t=until(lambda:[r for r in table() if r[1]==str(L.pid)],120);print("  switched off again: role back after",t,"s",flush=True)
L.send_signal(signal.SIGTERM);print("8 launcher ended with status",L.wait(60))
t=time.time();L=start(E1);until(lambda:[x for x in table() if x[1]==str(L.pid)],60);time.sleep(15);k=[x[0] for x in table() if x[1]==str(L.pid)]
c=root+"/.cache/f/sidecars/code-care.json";a=[]
for _ in range(60):
    v=(J(c) or {}).get("atMs");a+=[v] if v and v not in a else [];time.sleep(.5)
print("9 sign of life: launcher record",J(root+"/.cache/f/sidecars/care.json")["wallMs"]//1000-int(time.time()),"s old; role's own record written every",[round((y-x)/1000) for x,y in zip(a,a[1:])],"s")
t=time.time();L.send_signal(signal.SIGTERM);s=L.wait(60);print("10 asked to end: launcher status",s,"after",round(time.time()-t,1),"s; role still there",[x[0] for x in table() if x[0] in k])
ls=root+"/.cache/f/sidecars/lease";E2={**env,"SEMIO_FLEET_SIDECAR_LEASE":ls,"SEMIO_FLEET_SIDECAR_LEASE_MS":"20000"};L=subprocess.Popen([BUN,E1,"care"],cwd=root,env=E2,stdin=subprocess.DEVNULL,stdout=open(log,"a"),stderr=subprocess.STDOUT,start_new_session=True);t=time.time();s=L.wait(120);print("11 no service renews the lease of 20 s: launcher ends with",s,"after",round(time.time()-t,1),"s")
env["SEMIO_SIDECAR_WATCH_MILLISECONDS"]="5000";L=start(E1);time.sleep(15);k=[x[0] for x in table() if x[1]==str(L.pid)];os.rename(copy,copy+"-gone");t=time.time();s=L.wait(120);time.sleep(1);print("12 copy gone: launcher ends with",s,"after",round(time.time()-t,1),"s; role still there",[x[0] for x in table() if x[0] in k]);os.rename(copy+"-gone",copy)
x=copy+"/files/tsconfig.json";open(x,"a").write(" ");n=os.path.getsize(log);L=start(E1);time.sleep(12);print("13 one byte changed in the copy:",[l[-200:] for l in open(log).read()[n:].splitlines() if "refused" in l][:1],"launcher stays",L.poll() is None);L.send_signal(signal.SIGTERM);L.wait(60)
for g in{G().get("pid"),*[int(x[0]) for x in table() if d in x[3] and "⌨️main" in x[3]]}:
    c=[x for x in table() if x[0]==str(g)]
    if c and d in c[0][3]:os.kill(int(g),signal.SIGTERM);print("guard of the trial ended:",g)
time.sleep(5);print("left running:",[(r[0],r[3][:120]) for r in table() if d in r[3]]);print("folder",d);print(open(log).read()[:3500])

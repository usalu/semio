"""🤝️ A real handover of the memory guard in a private folder and in observe mode: starts a guard with live's text from the trial copy, lays the givers, then the loop, and watches every 100 ms who writes the record and how old it gets. Ends its own guard by its number at the end. usage: real-handover.py [--together]"""
import glob,hashlib,json,os,shutil,subprocess,sys,tempfile,time
M=os.path.expanduser("~/.local/share/semio/bounded-mirrors/turn-9/");L="/Users/ueli/Documents/semio/";W="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/";X=os.path.dirname(os.path.abspath(__file__))+"/";BUN=sorted(glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun")))[0]
F={"🟦️.ts":"warden.ts","🤝️handover/🟦️.ts":"handover.ts","🤝️handover/🧬️schema/🔣️.json":"handover-schema.json","🔁️loop/🟦️.ts":"loop-one.ts"}
def put(p,src):
    assert not os.path.realpath(M+W+p).startswith(L);t=M+W+p+".new";shutil.copyfile(src,t);os.replace(t,M+W+p)
for p in F:put(p,L+W+p)
d=tempfile.mkdtemp(prefix="guard-",dir="/private/tmp/sg");w=d+"/warden";os.makedirs(w);open(w+"/mode","w").write("observe")
env={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_")};env.update(SEMIO_HOST_CAPACITY_DIRECTORY=d,LANG="en_US.UTF-8",BUN_RUNTIME_TRANSPILER_CACHE_PATH="0")
subprocess.run(["/bin/sh","-c",'"$0" "$1" --observe --directory "$2" </dev/null >"$2/out.txt" 2>&1 &',BUN,M+W+"⌨️main/🟦️.ts",d],cwd=M,env=env,start_new_session=True)
def state():
    try:s=json.load(open(w+"/state.json"));return s["pid"],s["code"][:8],time.time()-s["atMs"]/1000,s["mode"]
    except(OSError,ValueError):return None
def watch(seconds,until=None):
    worst=0;seen=[];t=time.time()
    while time.time()-t<seconds:
        s=state()
        if s:
            worst=max(worst,s[2])
            if not seen or seen[-1][:2]!=s[:2]:seen.append((s[0],s[1],round(time.time()-t,1)));assert s[3]=="observe"
            if until and s[1]!=until and time.time()-t>1 and len(seen)>1 and time.time()-t>seen[-1][2]+15:break
        time.sleep(.1)
    return seen,round(worst,1)
t=time.time()
while state() is None and time.time()-t<40:time.sleep(.2)
print("started",state(),flush=True);code=state()[1]
if "--control" in sys.argv:
    open(X+"control.ts","w",encoding="utf8").write(open(L+W+"🟦️.ts",encoding="utf8").read()+"\n/** 🧪️ A harmless change. */\n");F["🟦️.ts"]="control.ts"
steps=[("the loop arrives FIRST, without the givers",list(F)[3:]),("then the givers",list(F)[:3])] if "--wrong-order" in sys.argv else [("a harmless comment",["🟦️.ts"])] if "--control" in sys.argv else [("givers and loop together",list(F))] if "--together" in sys.argv else [("the givers arrive",list(F)[:3]),("the loop arrives",list(F)[3:])]
for name,ps in steps:
    for q in ps:put(q,X+F[q])
    seen,worst=watch(100,code);print(name,"| who wrote (pid, code, after s):",seen,"| oldest record",worst,"s",flush=True);code=state()[1]
print("status",open(w+"/handover-status.json").read() if os.path.exists(w+"/handover-status.json") else "none");print("record of the hold",os.path.exists(w+"/lasting-hold.json"))
pid=state()[0];print("now",state());os.kill(pid,15);time.sleep(4)
alive=subprocess.run(["ps","-axo","pid=,command="],capture_output=True,text=True,errors="replace",env={**os.environ,"LC_CTYPE":"UTF-8"}).stdout;print("left running:",[l[:90] for l in alive.splitlines() if d in l]);print(open(d+"/out.txt").read()[-500:]);log=w+"/warden.log";print(open(log).read()[-900:] if os.path.exists(log) else "no log")

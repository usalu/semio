"""📞️ Real calls through the installed `repo` and the sealed door, for right after the landing of waiting small: a command that gets room at once, a refusal, a help text, one call each of `repo stage`, `repo land` and `repo cargo` that changes nothing, and a command that has to wait. Waiting uses a capacity folder of its own, filled by a holder, so nobody else is held up. After the landing the last one must say "left outside: True" and end with its own code 7; before it, it waits in place. usage, from the checkout root: python3 -I outside/real-call.py"""
import ctypes,glob,json,os,subprocess,tempfile,time
lib=ctypes.CDLL("/usr/lib/libproc.dylib");R=os.getcwd();BUN=sorted(glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun")))[0]
def foot(p):
    b=(ctypes.c_uint64*64)();return b[9]/1048576 if lib.proc_pid_rusage(p,4,ctypes.byref(b))==0 else 0
MANIFEST=subprocess.run(["git","-c","core.quotepath=off","ls-files","🧰️framework/**/Cargo.toml"],capture_output=True,text=True).stdout.splitlines()[0]
env={**{k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_")},"SEMIO_LANGUAGE":"en"}
for words in(["capacity","status"],["--help"],["no-such-command"],["stage","--help"],["capacity","run","--memory=64","--","/bin/echo","ran"],["land","status"],["stage","lock",os.path.expanduser("~/.local/share/semio/a-restart-is-supervised-through-the-door-role-stage")],["cargo","--store=shared","--configuration=prototype","--","metadata","--no-deps","--offline","--format-version","1","--manifest-path",MANIFEST]):
    t=time.time()
    try:r=subprocess.run(["repo",*words],env=env,stdin=subprocess.DEVNULL,capture_output=True,text=True,errors="replace",timeout=120);print(f"{' '.join(words)[:60]}: exit {r.returncode}, {time.time()-t:.1f} s, {len(r.stdout)} characters out",flush=True)
    except subprocess.TimeoutExpired:print(" ".join(words),"NO END in 120 s",flush=True)
d=tempfile.mkdtemp(prefix="real-",dir="/private/tmp/sg");c=d+"/capacity";q=lambda p:json.dumps("file://"+R+"/"+p,ensure_ascii=False)
open(d+"/holder.ts","w").write(f'''import{{newHostCapacityIdV1,withHostCapacityV1}}from{q("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts")};
import{{BUILD_HOST_CAPACITY_POLICY_V1 as policy}}from{q("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts")};
const host={{version:1,platform:"darwin",cores:1000,totalMegabytes:1048576,availableMegabytes:1048576,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1,openFilesMaximum:245760,attachedImages:null}};
await withHostCapacityV1({{directory:{json.dumps(c)},policy,request:{{id:newHostCapacityIdV1(),operation:"run",priority:"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:1044000,minimumMegabytes:1044000,perJobMegabytes:0,cpuPerJob:1,retainReservation:true}},control:{{signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined}},environment:{{LANG:"en_US.UTF-8"}},write:()=>undefined,observe:async()=>0,sample:async()=>({{host:{{...host,atMs:Date.now()}},swappedOutMegabytes:0}})}},async()=>{{process.stdout.write("held");await new Promise(a=>process.stdin.once("end",a).resume());}});process.exit(0);''')
h=subprocess.Popen([BUN,d+"/holder.ts"],env=env,stdin=subprocess.PIPE,stdout=subprocess.PIPE);assert h.stdout.read(4)==b"held"
out=open(d+"/out.txt","w");p=subprocess.Popen(["repo","capacity","run","--memory=768","--","/bin/sh","-c","echo ran; exit 7"],env={**env,"SEMIO_HOST_CAPACITY_DIRECTORY":c},stdin=subprocess.DEVNULL,stdout=out,stderr=out);t=time.time()
def tree():
    rows={};mine={p.pid}
    for l in subprocess.run(["ps","-axww","-o","pid=,ppid=,command="],capture_output=True,text=True,errors="replace",env={**os.environ,"LC_CTYPE":"UTF-8"}).stdout.splitlines():
        a=l.split(None,2)
        if len(a)==3:rows[int(a[0])]=(int(a[1]),a[2])
    grew=True
    while grew:
        new={k for k,v in rows.items() if v[0] in mine}-mine;mine|=new;grew=bool(new)
    return[(k,rows[k][1]) for k in mine if k in rows]
most=0;left=False
while time.time()-t<80 and p.poll() is None and not left:
    time.sleep(2);rows=tree();most=max(most,sum(foot(k) for k,_ in rows));left=any("🚶️outside/📜️script.ts" in x for _,x in rows)
time.sleep(5);rows=tree();print(f"waiting: left outside: {left} after {time.time()-t:.0f} s; {len(rows)} programs hold {sum(foot(k) for k,_ in rows):.0f} MB, at most {most:.0f}",flush=True)
h.stdin.close()
try:p.wait(90)
except subprocess.TimeoutExpired:print("NO END 90 s after there was room")
text=open(d+"/out.txt").read();print("ended with",p.poll(),"(7 is right); the command ran",text.count("\nran")+text.startswith("ran"),"time(s); rows left:",len(glob.glob(c+"/queue/*.json")),"waiting,",len(glob.glob(c+"/grants/*.json")),"granted; output in",d)

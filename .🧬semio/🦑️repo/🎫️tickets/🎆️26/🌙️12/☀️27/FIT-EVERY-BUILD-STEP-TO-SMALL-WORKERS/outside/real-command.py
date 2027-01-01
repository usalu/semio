"""🎬️ The real `capacity run` of the door body in the copy turn-9, behind a stand-in for the sealed door (supervisor, role): waits, goes outside, comes back, runs its command once with its own exit code. With --twice the machine is full again right after the inputs were read, so the command has to go outside a second time. With --full-again the machine is full once more the moment the second grant is given, so the command has to read its inputs again beside a grant that only waits for it. With --warden the memory warden says "hold" just before there is room, for 10 s: nothing may be admitted until it lets go. usage: python3 -I outside/real-command.py [--twice|--full-again|--warden]"""
import glob,json,os,subprocess,sys,tempfile,threading,time
M=os.path.expanduser("~/.local/share/semio/bounded-mirrors/turn-9");BUN=sorted(glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun")))[0];B=M+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";q=lambda s:json.dumps("file://"+s,ensure_ascii=False)
d=tempfile.mkdtemp(prefix="cmd-",dir="/private/tmp/sg");c=d+"/capacity"
env={k:v for k,v in os.environ.items() if not k.startswith(("SEMIO_HOST_","SEMIO_STALE_","SEMIO_SCRIPT_"))};env.update(SEMIO_LANGUAGE="en",SEMIO_HOST_CAPACITY_DIRECTORY=c,SEMIO_REPO_SELF_REINSTALL="off",BUN_RUNTIME_TRANSPILER_CACHE_PATH="0")
open(d+"/worker.ts","w").write(f'''process.argv=[process.execPath,{json.dumps(d+"/door.ts")},...process.argv.slice(2)];const{{runBuildDoorMainV1}}=await import({q(B+"🚪️door/🏃️main/🟦️.ts")});await runBuildDoorMainV1({json.dumps(M)},process.argv.slice(2),process.env);''')
S=q(B+"🧷️format-stamps/🔄️reexec/🤝️supervision/🟨️.mjs")
open(d+"/role.ts","w").write(f'''import{{spawn}}from"node:child_process";const S=await import({S});spawn(process.execPath,[{json.dumps(d+"/worker.ts")},...process.argv.slice(2)],{{stdio:"inherit",env:S.relaySupervisionV1?S.relaySupervisionV1(process.env):process.env}}).once("close",code=>{{process.exitCode=code??1;}});''')
open(d+"/door.ts","w").write(f'''import{{spawn}}from"node:child_process";import{{superviseWorkersV1}}from{S};import{{existsSync}}from"node:fs";const outside=()=>import({q(B+"🚪️door/🚶️outside/🟦️.ts")}),old=process.env.OLD_DOOR==="1",environment={{...process.env}};if(!old&&existsSync(new URL({q(B+"🚪️door/🚶️outside/📜️script.ts")})))environment.SEMIO_HOST_QUEUE_DOOR=String(process.pid);const settle=old||environment.SEMIO_HOST_QUEUE_OFFER===undefined?()=>{{}}:(await outside()).watchHostQueueOfferV1(environment);const code=await superviseWorkersV1({{argv:process.argv.slice(2),environment,run:async(argv,next)=>{{const env=old||next.SEMIO_HOST_QUEUE_TICKET===undefined?next:(await outside()).standOutsideV1(argv,next);return new Promise(a=>spawn(process.execPath,[{json.dumps(d+"/role.ts")},...argv],{{stdio:"inherit",env}}).once("close",a));}}}});settle();process.exitCode=code;''')
dead=f'''import{{newHostCapacityIdV1,withHostCapacityV1}}from{q(M+"/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts")};import{{BUILD_HOST_CAPACITY_POLICY_V1 as policy}}from{q(B+"🌡️host-capacity/🎛️control/🟦️.ts")};
const host={{version:1,platform:"darwin",cores:1000,totalMegabytes:1048576,availableMegabytes:1048576,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1,openFilesMaximum:245760,attachedImages:null}};
await withHostCapacityV1({{directory:{json.dumps(c)},policy,request:{{id:newHostCapacityIdV1(),operation:"run",priority:"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:Number(process.argv[2]),minimumMegabytes:Number(process.argv[2]),perJobMegabytes:0,cpuPerJob:1,retainReservation:true}},control:{{signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined}},environment:{{LANG:"en_US.UTF-8"}},write:()=>undefined,observe:async()=>0,sample:async()=>({{host:{{...host,atMs:Date.now()}},swappedOutMegabytes:0}})}},async()=>{{process.stdout.write("held");await new Promise(a=>process.stdin.once("end",a).resume());}});process.exit(0);'''
open(d+"/holder.ts","w").write(dead)
guarded="--warden" in sys.argv;full="--full-again" in sys.argv;twice="--twice" in sys.argv or full;sys.argv=[x for x in sys.argv if x not in("--twice","--full-again","--warden")]
words=["repo","capacity","run","--memory=768",*sys.argv[1:],"--","/bin/sh","-c","echo THE-COMMAND-RAN; exit 7"]
def hold(megabytes=1044000):
    h=subprocess.Popen([BUN,d+"/holder.ts",str(megabytes)],env=env,stdin=subprocess.PIPE,stdout=subprocess.PIPE);assert h.stdout.read(4)==b"held";return h
h=hold()
out=open(d+"/out.txt","w");t=time.time();p=subprocess.Popen([BUN,d+"/door.ts",*words],cwd=M,env=env,stdin=subprocess.DEVNULL,stdout=out,stderr=out);left=None
while p.poll() is None and time.time()-t<int(os.environ.get("WAIT_SECONDS","100")):
    time.sleep(1);x=subprocess.run(["ps","-o","command=","-p",str(p.pid)],capture_output=True,text=True,errors="replace",env={**os.environ,"LC_CTYPE":"UTF-8"}).stdout
    if "🚶️outside/📜️script.ts" in x and left is None:left=round(time.time()-t)
    if left and time.time()-t>left+6:break
says=[False]
def say():
    f=c+"/warden/state.json";os.makedirs(c+"/warden",exist_ok=True);z=dict.fromkeys(("swapUsedMegabytes","swapOutMegabytesPerSecond","compressedMegabytes","swapFreeMegabytes","swapVolumeFreeMegabytes"),0)
    json.dump({"version":1,"atMs":int(time.time()*1000),"pid":os.getpid(),"mode":"enforce","code":"trial","host":{"totalMegabytes":1048576,"availableMegabytes":100,"pressure":"normal",**z},"level":"danger" if says[0] else "calm","hold":says[0],"guardMegabytes":1,"dangerMegabytes":1,"resumeMegabytes":1,"swapRoomMegabytes":0,"headroomMegabytes":0,"headroomGuardMegabytes":0,"headroomDangerMegabytes":0,"subjects":{"count":0,"megabytes":0,"byKind":{}},"suspended":[],"counters":{"suspended":0,"resumed":0,"cancelled":0,"ticks":1},"lastAlarms":[],"overhead":{"tickMillisecondsP50":0,"tickMillisecondsP95":0,"cpuBasisPoints":0,"residentMegabytes":0}},open(f+".new","w"));os.replace(f+".new",f)
def keep():
    while True:say();time.sleep(1)
if guarded:says[0]=True;say();threading.Thread(target=keep,daemon=True).start();time.sleep(3)
print("went outside after",left,"s");h.stdin.close()
if guarded:
    h.wait(30);time.sleep(10);so=open(d+"/out.txt").read();given=[x for x in glob.glob(c+"/grants/*.json")];print("WHILE THE WARDEN HOLDS: granted",len(given),"ran",so.count("THE-COMMAND-RAN"),"ended",p.poll() is not None,"waiting",len(glob.glob(c+"/queue/*.json")));says[0]=False
if twice:
    while "keeping the command grant" not in open(d+"/out.txt").read() and p.poll() is None:time.sleep(.02)
    h=hold(1035700);again=time.time()
    while p.poll() is None and open(d+"/out.txt").read().count("its programs end now")<2 and time.time()-again<70:time.sleep(.5)
    print("second time outside after",round(time.time()-again),"s:",open(d+"/out.txt").read().count("its programs end now")==2);time.sleep(4);h.stdin.close()
    if full:
        while open(d+"/out.txt").read().count("keeping the command grant")<2 and p.poll() is None:time.sleep(.02)
        h=hold();print("full again as soon as the second grant was given");again=time.time()
        while p.poll() is None and time.time()-again<60:
            time.sleep(6);print("  after",round(time.time()-again),"s grants:",sorted((json.load(open(x)).get("reservedMegabytes"),"offered" if "handover" in open(x).read() else "") for x in glob.glob(c+"/grants/*.json")),"waiting:",[json.load(open(x))["request"].get("label",json.load(open(x))["request"]["operation"]) for x in glob.glob(c+"/queue/*.json")],flush=True)
        h.stdin.close()
try:p.wait(90)
except subprocess.TimeoutExpired:print("no end");p.terminate()
text=open(d+"/out.txt").read();print("exit",p.poll(),"| ran",text.count("THE-COMMAND-RAN"),"time(s) | queue",len(glob.glob(c+"/queue/*.json")),"grants",len(glob.glob(c+"/grants/*.json")));print("\n".join(l[:230] for l in text.splitlines() if l.startswith("[capacity]") or "rror" in l or "RAN" in l))

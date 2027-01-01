"""🪦️ A caller that really dies while its command waits outside: once its pipe dies with it, once the output goes into a file. Uses the copy turn-9 (laid by all-again.sh) and a capacity folder of its own. usage: python3 -I outside/dead-caller.py"""
import glob,json,os,subprocess,sys,tempfile,time
M=os.path.expanduser("~/.local/share/semio/bounded-mirrors/turn-9");BUN=sorted(glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun")))[0]
B=M+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";G=M+"/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";q=lambda s:json.dumps("file://"+s,ensure_ascii=False)
env={k:v for k,v in os.environ.items() if not k.startswith(("SEMIO_HOST_","SEMIO_STALE_","SEMIO_SCRIPT_"))};env["SEMIO_LANGUAGE"]="en"
def ask(mb,priority="interactive"):return '{id:newHostCapacityIdV1(),operation:"run",priority:"%s",minimumJobs:1,preferredJobs:1,fixedMegabytes:%d,minimumMegabytes:%d,perJobMegabytes:0,cpuPerJob:1,retainReservation:true}'%(priority,mb,mb)
def world():
    d=tempfile.mkdtemp(prefix="dead-",dir="/private/tmp/sg");c=d+"/capacity"
    open(d+"/holder.ts","w").write(f'''import{{newHostCapacityIdV1,withHostCapacityV1}}from{q(G)};
import{{BUILD_HOST_CAPACITY_POLICY_V1 as policy}}from{q(B+"🌡️host-capacity/🎛️control/🟦️.ts")};
const host={{version:1,platform:"darwin",cores:1000,totalMegabytes:1048576,availableMegabytes:1048576,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1,openFilesMaximum:245760,attachedImages:null}};
await withHostCapacityV1({{directory:{json.dumps(c)},policy,request:{ask(1044000)},control:{{signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined}},environment:{{LANG:"en_US.UTF-8"}},write:()=>undefined,observe:async()=>0,sample:async()=>({{host:{{...host,atMs:Date.now()}},swappedOutMegabytes:0}})}},async()=>{{process.stdout.write("held");await new Promise(a=>process.stdin.once("end",a).resume());}});process.exit(0);''')
    ticket=json.dumps({"version":1,"directory":c,"arrivedAtMs":int(time.time()*1000),"request":{"id":"deadcaller01","operation":"run","priority":"interactive","minimumJobs":1,"preferredJobs":1,"fixedMegabytes":768,"minimumMegabytes":768,"perJobMegabytes":0,"cpuPerJob":1}})
    open(d+"/door.ts","w").write(f'import{{writeFileSync}}from"node:fs";writeFileSync({json.dumps(d+"/came-back")},"yes");')
    h=subprocess.Popen([BUN,d+"/holder.ts"],env=env,stdin=subprocess.PIPE,stdout=subprocess.PIPE);assert h.stdout.read(4)==b"held";return d,c,h,ticket
for name in("pipe","file"):
    d,c,h,ticket=world();e={**env,"SEMIO_HOST_QUEUE_TICKET":ticket};script=B+"🚪️door/🚶️outside/📜️script.ts"
    caller=subprocess.Popen([sys.executable,"-I","-c",'''import subprocess,sys,time
out=subprocess.PIPE if sys.argv[1]=="pipe" else open(sys.argv[2]+"/out.txt","w")
p=subprocess.Popen(sys.argv[3:],stdin=subprocess.DEVNULL,stdout=out,stderr=out);print(p.pid,flush=True);time.sleep(12)''',name,d,BUN,script,"[]",d+"/door.ts"],env=e,stdout=subprocess.PIPE,text=True)
    pid=int(caller.stdout.readline());caller.wait();died=time.time();alive=lambda:subprocess.run(["ps","-o","stat=","-p",str(pid)],capture_output=True,text=True).stdout.strip() not in("","Z")
    print(name,"caller gone; program waits:",alive(),"rows in the queue:",len(glob.glob(c+"/queue/*.json")),flush=True)
    while alive() and time.time()-died<110:time.sleep(.5)
    print(name,"after",round(time.time()-died),"s: program waits:",alive(),"| queue rows:",len(glob.glob(c+"/queue/*.json")),"| came back:",os.path.exists(d+"/came-back"),flush=True)
    if name=="file":print("  file says:",open(d+"/out.txt").read().strip().splitlines()[-1][:200])
    h.stdin.close();h.wait(20);time.sleep(6)
    print(name,"after room is free: came back:",os.path.exists(d+"/came-back"),"| grants:",len(glob.glob(c+"/grants/*.json")),"| still running:",alive(),flush=True)

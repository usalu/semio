import ctypes,json,os,struct,subprocess,sys,time
W="/private/tmp/claude-501/s/973194123562/scratchpad/native-4";lib=ctypes.CDLL("/usr/lib/libproc.dylib")
def start(pid):
    b=ctypes.create_string_buffer(136);lib.proc_pidinfo(pid,3,0,b,136);s,u=struct.unpack_from("QQ",b.raw,120);return s*1000+u//1000
boot=json.load(open(os.path.expanduser("~/Library/Caches/semio/host-capacity/boot.json")))["bootAtMs"]
kids=[subprocess.Popen(["/bin/sleep","170"]) for _ in range(11)];time.sleep(.3);now=int(time.time()*1000)
big=int(sys.argv[1]);D={}
for s in("control","policy"):
    root=f"{W}/native-trial-{s}-CHECK-ONLY-stage"
    for p in("f13dd8e56ed6eba9e05594ab897762c9965f540b17ab90b03841f32c0117909f","41db3ec74b40c4ae924648e5c5a6153b2c2e89e04544bf585ff7d52db2fa83f9"):
        C=f"{root}/.cache/ledger-{p[:6]}-{big}";os.makedirs(C+"/grants",exist_ok=True);os.makedirs(C+"/queue",exist_ok=True)
        json.dump({"bootAtMs":boot,"uptimeMs":1,"bootSession":"trial"},open(C+"/boot.json","w"))
        def row(i,op,mb,k,label=None):
            d={"id":i,"operation":op,"jobs":1,"cpu":1,"reservedMegabytes":mb,"admittedAtMs":now-1000,"observedMegabytes":1,"pid":kids[k].pid,"startMs":start(kids[k].pid),"bootAtMs":boot,"arrivedAtMs":now-1500,"retainReservation":True,"priority":"interactive"}
            json.dump(d,open(f"{C}/grants/{i}.json","w"))
        for k,mb in enumerate((381,379,370,370,368,368,368,367)):row(f"service{k}xxxxxxxxxxxxxxx",  "interactive-service",mb,k)
        row("buildxxxxxxxxxxxxxxxxx","run",big,8)
        for k,(i,mb) in enumerate((("call256xxxxxxxxxxxxxxx",256),("call512xxxxxxxxxxxxxxx",512))):
            json.dump({"request":{"id":i,"operation":"tool-query","priority":"batch","minimumJobs":1,"preferredJobs":1,"fixedMegabytes":mb,"perJobMegabytes":0,"cpuPerJob":1},"pid":kids[9+k].pid,"startMs":start(kids[9+k].pid),"arrivedAtMs":now-900+k,"weight":1},open(f"{C}/queue/{now-900+k:014d}-{i}.json","w"))
        h=f"{root}/.cache/home-{p[:6]}";env={"HOME":h,"PATH":os.environ["PATH"],"USER":"ueli","TMPDIR":root+"/.cache/tmp","SEMIO_LANGUAGE":"en","SEMIO_REPO_SELF_REINSTALL":"off","SEMIO_HOST_CAPACITY_DIRECTORY":C,"SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES":"16384"}
        prof=f'(version 1)(allow default)(deny file-write*)(allow file-write* (subpath "{W}") (subpath "/dev"))'
        for a in(["--json"],):
            try:r=subprocess.run(["/usr/bin/sandbox-exec","-p",prof,f"{h}/.local/share/semio/repo/g/{p}/repo","capacity","status",*a],cwd=root,env=env,capture_output=True,text=True,timeout=14)
            except subprocess.TimeoutExpired:print(s,p[:6],a[-1],"timeout");continue
            try:
                d=json.loads(r.stdout);e=d.get("evaluation",d);json.dump({"stage":s,"program":p[:6],"dir":C,"root":root,"status":d},open(C+"/status.json","w"));print(s,p[:6],a[-1],"available",d.get("availableMegabytes") or d.get("host",{}).get("availableMegabytes"),"floor",e.get("floorMegabytes"),"spare",e.get("headroomMegabytes"),"lane",e.get("laneMegabytes"),"grants",d.get("runningGrants",len(d.get("grants",[])) if isinstance(d.get("grants"),list) else None),"waiting",d.get("waitingRequests"),[(x["id"][:7],x["verdict"],x["reason"],x["reservedMegabytes"]) for x in e.get("decisions",[])])
            except Exception:print(s,p[:6],a[-1],"exit",r.returncode,(r.stdout+r.stderr)[-160:].replace("\n"," "))
subprocess.run([os.path.expanduser("~/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"),"/private/tmp/claude-501/s/973194123562/scratchpad/judge.ts",str(big)],timeout=40)
for k in kids:k.kill()

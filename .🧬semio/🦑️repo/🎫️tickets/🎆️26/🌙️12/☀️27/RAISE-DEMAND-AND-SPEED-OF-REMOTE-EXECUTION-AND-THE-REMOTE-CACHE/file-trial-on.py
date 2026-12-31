"""🧪️ The owed trial of the class `test-file` on one worker: tool store read before and after (publication-proof.py), disk before and after, then one file of a stage that must pass and the same file of a broken copy that must fail there. Each job goes through class-trial.py (512 MB, tied to the worker, sent when the scheduler's table shows room), so every mark returns also after a kill. Usage, from the checkout root on the hub: python3 -I file-trial-on.py <worker> <stage> <broken stage> <test file>. Exit 0: green passed, broken failed, nothing unknown published, marks as before."""
import json,os,re,subprocess,sys,time
HERE=os.path.dirname(os.path.abspath(__file__))+"/";W,good,bad,path=sys.argv[1:5];HOME=os.path.expanduser("~/");D=HOME+".local/share/semio/rce-logs/"+time.strftime("%Y%m%d")+"/trials/"+W+time.strftime("-%H%M%S-");os.environ.update(SEMIO_REPO_SELF_REINSTALL="off",BUN_RUNTIME_TRANSPILER_CACHE_PATH="0",OFFER_MEGABYTES="512");PROOF=HERE+"../FAST-LANDINGS-AND-TESTS/publication-proof.py"
say=lambda *w:print(time.strftime("%H:%M:%S"),*w,flush=True)
def host():
    h=json.load(open(f"/Users/Shared/semio-store/v1/origins/{W}/memory.json"));say("disk GiB",round(h["host"]["swapVolumeFreeMegabytes"]/1024,2),"available",h["host"]["availableMegabytes"],h["level"])
def proof(*a):
    r=subprocess.run(["python3","-I",PROOF,*a],capture_output=True,text=True);say("proof",a[0],"exit",r.returncode,(r.stdout+r.stderr).strip()[-600:]);return r.returncode
def room(seconds=1500):
    end=time.time()+seconds
    while time.time()<end:
        try:
            r=[m for m in json.loads(open(HOME+".local/share/semio/rce-logs/20261230/load-room.jsonl").read().strip().rsplit("\n",1)[-1])["machines"] if m["origin"]==W][0]
            if r["headroom"] and r["free"]>=600:return True
        except (OSError,ValueError,LookupError):pass
        time.sleep(5)
    say("no room of 600 MB in",seconds,"s");return False
def job(name,stage):
    if not room():return ""
    log=D+name+".log";subprocess.run(["python3","-I",HERE+"class-trial.py","test-file",W,log,"600","--",HOME+".local/bin/bun",HERE+"offer-one-machine.ts",W,"tests",stage,path],stdout=subprocess.DEVNULL)
    said=open(log).read();out=open(log+".out",errors="replace").read() if os.path.exists(log+".out") else "";say(name,"| marks as before" if "marks as before" in said else "| ATTENTION, MARKS MAY DIFFER");say(said.strip()[-900:]);say(out.strip()[-1500:]);return out
passed=lambda t:bool(re.search(r'"passed":\s*true',t));failed=lambda t:bool(re.search(r'"passed":\s*false',t))
host();first=proof("read",W,D+"before.json");a=""
for _ in range(4):
    a=job("green",good)
    if "TAIL exit" in a or passed(a) or '"passed":true' in a:break
b=job("broken",bad) if passed(a) else ""
last=proof("read",W,D+"after.json");seen=proof("compare",D+"before.json",D+"after.json") if first==last==0 else 3
if seen==1:seen=proof("explain",D+"after.json")
host();ok=passed(a) and failed(b) and seen in(0,2);say("RESULT",W,"green",passed(a),"broken fails",failed(b),"publications",seen,"CLEAN" if ok else "NOT CLEAN");sys.exit(0 if ok else 1)

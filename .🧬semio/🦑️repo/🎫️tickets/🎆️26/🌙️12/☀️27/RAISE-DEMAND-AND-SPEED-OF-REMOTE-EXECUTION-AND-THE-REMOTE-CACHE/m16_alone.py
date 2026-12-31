"""🤫️ Keeps test files away from g1-m16 while a large check runs there: takes the standing opening of the class back and sets the same one again afterwards (same end, reason and author), also when the caller fails or is killed (a guard of its own session watches for that). Waits until the test files that are running there have ended. Import from a script beside it."""
import json,os,subprocess,sys,time
MARKS=".cache/f/sidecars/build-scheduler.drain.json";OPS=".cache/f/sidecars/build-scheduler.operations.json";ENTRY="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🏃️entry/🟦️.ts"
def drain(*w):
    r=subprocess.run([os.path.expanduser("~/.local/bin/bun"),ENTRY,"drain",*w,"--language=en"],capture_output=True,text=True,timeout=60,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off","BUN_RUNTIME_TRANSPILER_CACHE_PATH":"0"});return r.returncode==0,(r.stdout+r.stderr).strip()[-300:]
GUARD="""import json,os,subprocess,sys,time
pid,marks,key,words=int(sys.argv[1]),sys.argv[2],sys.argv[3],json.loads(sys.argv[4])
while True:
    try:os.kill(pid,0)
    except OSError:break
    time.sleep(1)
for _ in range(20):
    if any(r["origin"]==key and r["untilMs"]>time.time()*1000 for r in json.load(open(marks))["rows"]):break
    subprocess.run(words,timeout=60,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL);time.sleep(6)
"""
class Alone:
    def __init__(self,say):self.say=say;self.row=None
    def words(self):return ["open","g1-m16","--only=test-file","--reason="+self.row["reason"],"--until="+time.strftime("%Y-%m-%dT%H:%M:%SZ",time.gmtime(self.row["untilMs"]/1000)),"--by="+self.row["setBy"]]
    def __enter__(self):
        self.row=next((r for r in json.load(open(MARKS))["rows"] if r["origin"]=="open.test-file.g1-m16" and r["untilMs"]>time.time()*1000),None)
        if self.row:
            words=[os.path.expanduser("~/.local/bin/bun"),ENTRY,"drain",*self.words(),"--language=en"]
            subprocess.Popen([sys.executable,"-I","-c",GUARD,str(os.getpid()),MARKS,self.row["origin"],json.dumps(words)],start_new_session=True,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off","BUN_RUNTIME_TRANSPILER_CACHE_PATH":"0"},stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
            self.say("test files paused on g1-m16:",drain("clear","g1-m16","--only=test-file")[0])
        end=time.time()+900
        while time.time()<end and any((o.get("worker")or{}).get("origin")=="g1-m16" and any(p["name"]=="semio-need-class" and p["value"]=="test-file" for p in o["platform"]) for o in json.load(open(OPS))["operations"]):time.sleep(3)
        return self
    def __exit__(self,*_):
        if self.row is None or self.row["untilMs"]<=time.time()*1000:return
        for _ in range(20):
            ok,text=drain(*self.words())
            if ok:self.say("test files open again on g1-m16");return
            time.sleep(6)
        self.say("ATTENTION: test files could not be opened again on g1-m16:",text)

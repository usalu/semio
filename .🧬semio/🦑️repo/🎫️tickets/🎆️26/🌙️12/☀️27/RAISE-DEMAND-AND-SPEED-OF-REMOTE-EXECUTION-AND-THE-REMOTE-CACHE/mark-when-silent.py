"""🔕️ The second watcher of an interim opening, independent of the first: sets the machine's mark when the first watcher is gone, when it has not confirmed for 120 s that every limit holds (its beat), or when the opening has lasted 30 minutes without such a confirmation in the last 60 s. Looks every 20 s and ends once a mark stands. Usage, from the checkout root on the hub: python3 -I mark-when-silent.py <worker> <process number of the first> <beat file> <log>; --test runs its cases."""
import json,os,subprocess,sys,time
MARKS=".cache/f/sidecars/build-scheduler.drain.json";ENTRY="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🏃️entry/🟦️.ts"
def reason(now,alive,beat,renewed):
    if not alive:return "its first watcher is gone"
    if now-beat>120:return "its first watcher has not confirmed the limits for 120 s"
    if now-renewed>=1800 and now-beat>60:return "30 minutes are over and nothing confirms the limits"
    return None
def test():
    assert reason(1000,True,990,900) is None and reason(1000,False,999,900) and reason(1000,True,879,900) and reason(3000,True,2939,1100) and reason(3000,True,2990,1100) is None
    print("all pass")
def main(w,pid,beat,log):
    def say(t):open(log,"a").write(time.strftime("%Y-%m-%dT%H:%M:%S ")+"second watcher: "+t+"\n")
    marked=lambda:any(r["origin"]==w and r["untilMs"]>time.time()*1000 for r in json.load(open(MARKS))["rows"])
    began=renewed=time.time();say("begins")
    while True:
        time.sleep(20);now=time.time()
        try:os.kill(int(pid),0);alive=True
        except OSError:alive=False
        try:b=float(open(beat).read())
        except (OSError,ValueError):b=began
        why=reason(now,alive,b,renewed)
        if why is None:
            if now-renewed>=1800:renewed=now;say("30 minutes over, every limit confirmed, goes on")
            continue
        try:
            if marked():say("the mark stands, ends");return
        except (OSError,ValueError):pass
        r=subprocess.run([os.path.expanduser("~/.local/bin/bun"),ENTRY,"drain","set",w,f"--reason=closed by its second watcher: {why}","--for=72h","--by=remote-cache-exec","--language=en"],capture_output=True,text=True,timeout=60,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off","BUN_RUNTIME_TRANSPILER_CACHE_PATH":"0"});say(f"{why}: set the mark, exit {r.returncode}")
test() if sys.argv[1:]==["--test"] else main(*sys.argv[1:])

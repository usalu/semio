"""Asks g1-m12 once an hour for the size of `~/.cache/semio` (category `user-cache` of its status) until it is counted to the end, at most twelve times; reading only. Ends early when `STOP-M12-CACHE` exists in the generated folder."""
import json,os,subprocess,time
T=os.path.dirname(os.path.abspath(__file__))+"/🗑️generated/";E={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"}
for turn in range(12):
    for _ in range(120):
        if os.path.exists(T+"STOP-M12-CACHE"): raise SystemExit
        time.sleep(30)
    try:
        o=subprocess.run(["lockf","-k","/private/tmp/claude-501/s/520699792670/scratchpad/mesh.lock","repo","fleet","mesh","call","g1-m12","status","--json","--language=en"],capture_output=True,timeout=300,env=E,cwd="/Users/ueli/Documents/semio").stdout.decode(errors="replace");c=next(x for x in json.JSONDecoder().raw_decode(o[o.index('{"ok"'):])[0]["result"]["disk"]["categories"] if x["name"]=="user-cache")
    except Exception as e: print(time.strftime("%T"),"m12 no answer",type(e).__name__,flush=True);continue
    if c["bytes"] is None: print(time.strftime("%T"),"m12 user-cache not known at the moment",flush=True);continue
    print(time.strftime("%T"),"m12 user-cache",round(c["bytes"]/1e9,2),"GB",c["files"],"files","still counting" if c["partial"] else "M12 CACHE COUNTED",flush=True)
    if not c["partial"]: break
else: print(time.strftime("%T"),"M12 CACHE not counted after twelve hours",flush=True)

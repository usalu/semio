"""🚪️ Rings when the gate that runs on a Mac is version 42: it then lists `.cache/live-tree` instead of answering "protected" (only the names of that one folder are asked for, and not kept). One question per Mac every <minutes>. Usage: gate-42-bell.py <hours> <minutes> <g1-m14> …"""
import json,os,subprocess,sys,time
end=time.time()+float(sys.argv[1])*3600;wait=float(sys.argv[2])*60;M=sys.argv[3:]
def new(m):
    try:q=subprocess.run(["repo","fleet","mesh","call",m,"listing","--json",'--input={"dirs":[".cache/live-tree"]}'],capture_output=True,text=True,timeout=60,cwd="/Users/ueli/Documents/semio",env={**os.environ,"SEMIO_LANGUAGE":"en"}).stdout;return json.JSONDecoder().raw_decode(q[q.find('{"ok"'):])[0]["result"]["rows"][0].get("error")!="protected"
    except (ValueError,KeyError,IndexError,subprocess.TimeoutExpired):return False
while time.time()<end:
    N=[m for m in M if new(m)]
    if N:print(time.strftime("%T"),"RING gate 42 runs on",*N,flush=True);break
    time.sleep(wait)

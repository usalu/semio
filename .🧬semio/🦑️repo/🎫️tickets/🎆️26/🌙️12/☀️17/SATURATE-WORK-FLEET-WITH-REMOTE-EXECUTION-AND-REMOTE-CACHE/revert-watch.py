"""⏪️ Reports worker puts that restore the content a hub put had replaced (sha256 equals the base of the hub's put, base equals its new content). Usage: revert-watch.py <since-epoch-ms> <interval-seconds> <rounds>. Read-only; ends with exit 3 at the first revert outside generated folders, else 0."""
import glob,json,os,sys,time
since,interval,rounds=int(sys.argv[1]),int(sys.argv[2]),int(sys.argv[3]); store="/Users/Shared/semio-store/v1/origins"
def events(origin):
    for segment in glob.glob(f"{store}/{origin}/segments/*.jsonl"):
        if os.path.getmtime(segment)*1000<since: continue
        for line in open(segment,errors="replace"):
            try: event=json.loads(line)
            except ValueError: continue
            if event.get("path") and event.get("sha256"): yield event,int(event["hlc"].split("-")[0])
for at in range(rounds):
    hub={}
    for event,when in events("g1-server"):
        if event.get("base"): hub.setdefault(event["path"],set()).add((event["base"],event["sha256"]))
    found=[(origin,when,event["path"]) for origin in os.listdir(store) if origin!="g1-server" for event,when in events(origin) if when>since and "🤖️generated" not in event["path"] and "schema-document-index" not in event["path"] and (event["sha256"],event.get("base")) in hub.get(event["path"],())]
    if found:
        for origin,when,path in found: print(origin,time.strftime("%H:%M:%S",time.localtime(when/1000)),path)
        sys.exit(3)
    if at+1<rounds: time.sleep(interval)
print("no revert")

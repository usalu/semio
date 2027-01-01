"""🧭️ Says for every machine whether one of our jobs may go there now, the mark on the hub's drain list first: its reason in full, who set it and whether it leaves the decision to a person; then people who wait, memory, disk, agent and the test fence. By reading only, but for the fence, which is asked only with `--fence`. Usage, from the checkout root on the hub: python3 -I where-now.py [--fence] [machine…]"""
import json,os,re,subprocess,sys,time
B="/Users/Shared/semio-store/v1/origins/";H=os.path.expanduser("~/.local/share/semio/rce-watch/");a=[x for x in sys.argv[1:] if x!="--fence"];M=a or sorted(x for x in os.listdir(B) if x.startswith("g1-m"))
D={x["origin"]:x for x in json.load(open(".cache/f/sidecars/build-scheduler.drain.json"))["rows"] if x["untilMs"]>time.time()*1000}
for m in M:
    r=D.get(m);mark="no mark" if not r else ("A PERSON DECIDES: " if re.search(r"user|owner|person|ueli|decides|author",r["reason"]) else "mark: ")+r["reason"][:170]+f" [{r['setBy']}, until {time.strftime('%d. %b',time.localtime(r['untilMs']/1000))}]"
    try:
        h=json.load(open(B+m+"/memory.json"));w=json.load(open(B+m+"/waiters.json"));c=json.load(open(B+m+"/sidecar-code.json"))["roles"]["agent"]["current"];old=time.time()-h["atMs"]/1000;s=f"waiting {w['count']}, grantable {w['grantableMegabytes']} MB, disk {h['host']['swapVolumeFreeMegabytes']/1024:.1f} GiB, {h['level']}, agent {'new' if c else 'old'}"+(f", RECORD {old:.0f} s OLD" if old>300 else "")
    except (OSError,KeyError,ValueError) as e:s="no record: "+type(e).__name__
    f=""
    if "--fence" in sys.argv:f=" | "+subprocess.run([sys.executable,"-I",H+"fenced-there.py",m],capture_output=True,text=True).stdout.strip()[9:110]
    print(m,"|",mark,"|",s+f)

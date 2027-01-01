"""🕳️ Clears the rebuildable areas of g1-m02 once, in a gap between its people's builds, by the word of the coordinating session (1 January 2027, about 06:05): only below 6 GiB free and above 4.5 (below 4 the collector may end work), with no request waiting and no program of its people booked except their idle services (programs the record does not name count as idle only up to 300 MB each; the collector itself keeps what any process holds), seen three times in a row 15 seconds apart; then a dry run that offers `rust`, the same look again, and the real run. Notes what was cleared and measures the room five minutes later. Ends after one run. Usage: clear-m02-in-a-gap.py <hours> [--try]"""
import json,re,subprocess,sys,time
M="g1-m02";O="/Users/Shared/semio-store/v1/origins/"+M+"/";J=lambda f:json.load(open(O+f));say=lambda *a:print(time.strftime("%d. %T"),*a,flush=True)
def look():
    """🔎️ `None` when all conditions hold, else the first that does not."""
    try:h,w,g=J("host.json"),J("waiters.json"),J("grants.json")
    except(OSError,ValueError):return "records unread"
    now=time.time()*1000;f=h["disk"]["freeBytes"]/2**30;busy=[x["operation"] for x in g.get("top",[]) if x["operation"]!="interactive-service"]
    if now-h["atMs"]>150000 or now-w["atMs"]>150000 or now-g["atMs"]>150000:return "records older than 150 s"
    n=g.get("count",0)-len(g.get("top",[]));rest=g.get("bookedMegabytes",0)-sum(x["bookedMegabytes"] for x in g.get("top",[]))
    if n>0 and rest>300*n:return f"{n} programs unnamed with {rest} MB"
    return f"free {f:.1f}, not below 6" if f>=6 else f"free {f:.1f}, not above 4.5" if f<=4.5 else f"{w['count']} waiting" if w["count"] else "runs "+",".join(busy[:3]) if busy else None
def run(real):
    o=subprocess.run([sys.executable,"collect-round.py"]+(["--real"] if real else [])+["--classes=repository-partitions",M],capture_output=True,text=True,timeout=560).stdout;return re.findall(r"(goes|stays)\s+([\d.]+) (\S+) (\S+)",o)
if "--try" in sys.argv:print("now:",look() or "all conditions hold");sys.exit()
end=time.time()+float(sys.argv[1])*3600;row=0;last=None;say("waiting for a gap on",M)
while time.time()<end:
    y=look();row=0 if y else row+1
    if (y or "")[:6]!=(last or "")[:6]:say("state:",y or "conditions hold");last=y
    if row>=3:
        d=run(False)
        if not any(a=="goes" and n=="rust" and float(s)>=2 for a,s,n,_ in d):say("dry run offers no rust:",d);row=0;time.sleep(900);continue
        y=look()
        if y:say("gap closed before the run:",y);row=0;continue
        b=J("host.json")["disk"]["freeBytes"]/2**30;p=next((x for x in J("partitions.json")["partitions"] if x["name"]=="r"),{});say("CLEARING, free",round(b,2),"store files",p.get("files"),"allocated GiB",round(p.get("allocatedBytes",0)/2**30,1),"dry",d);r=run(True);say("CLEARED",r);time.sleep(330);say("five minutes later free",round(J("host.json")["disk"]["freeBytes"]/2**30,2),"before",round(b,2));break
    time.sleep(15)
else:say("time is over, no gap")

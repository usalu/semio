"""📋️ How the fleet runs of this machine ended in a window: ran, refused by reason, waited. Read only. Usage, from the checkout root: python3 -I refusals-table.py <HH:MM> <HH:MM>"""
import collections,json,os,re,sys,time
day=time.strftime("%Y-%m-%d ");a,b=[time.mktime(time.strptime(day+x,"%Y-%m-%d %H:%M"))*1000 for x in sys.argv[1:3]];R=".cache/f/runs/";rows=[]
for name in os.listdir(R):
    try:
        if not a/1000-7200<os.path.getmtime(R+name)<b/1000+7200:continue
        run=json.load(open(R+name+"/run.json"));command=run.get("command","")
        if not a<=run["startedAtMs"]<b or not re.search(r"\bfleet run\b",command) or "mesh" in command:continue
        text=open(R+name+"/output.log",errors="replace").read()
    except (OSError,ValueError,KeyError):continue
    free=bool(re.search(r"--on[ =]any",command));code=run.get("exitCode");ran=bool(re.search(r"finished on g1-|: \d+ passed, ",text));waited=bool(re.search(r"waiting in the scheduler queue|waiting for a worker|has written no position",text) and re.search(r"waiting in the scheduler queue",text))
    reasons=re.findall(r"(?:refused by|excluded by|refused after accepting, by) ([a-z-]+)",text) or re.findall(r"(no ready checkout candidate|has no registration|no-cut|without stating a reason)",text)
    rows.append((free,ran,waited,reasons[-1] if reasons else "none named" if not ran else "-",code))
for free in(True,False):
    part=[r for r in rows if r[0]==free];lost=collections.Counter(r[3] for r in part if not r[1]);print("free" if free else "tied","jobs",len(part),"ran",sum(r[1] for r in part),"waited in the queue",sum(r[2] for r in part),"of these ran",sum(r[2] and r[1] for r in part),"not run by reason",dict(lost.most_common()))

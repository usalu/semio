"""Jobs this machine asked the workers for, from its own run logs: per worker how often it accepted, how often the job then ran there, and why not. Arguments: begin and end as HH:MM of today (local)."""
import calendar,collections,os,re,sys,time
R="/Users/ueli/Documents/semio/.cache/f/runs/";day=time.strftime("%Y-%m-%d ");a,b=(time.mktime(time.strptime(day+x,"%Y-%m-%d %H:%M")) for x in sys.argv[1:3]);W=collections.defaultdict(collections.Counter);jobs=0
for d in os.listdir(R):
    try: at=calendar.timegm(time.strptime(d[:15],"%Y%m%dT%H%M%S"))
    except ValueError: continue
    if not a<=at<b: continue
    try: t=open(R+d+"/output.log",errors="replace").read()
    except OSError: continue
    asked=re.findall(r"accepted by (g1-m\d\d)",t)
    if not asked and "declined" not in t: continue
    jobs+=1;last=asked[-1] if asked else None
    for m in set(asked)|set(re.findall(r"(g1-m\d\d): declined",t)):
        no=re.findall(m+r": declined \(([^\n]{0,400})",t);W[m]["asked"]+=1
        if m==last and not no: W[m]["ran"]+=1
        else: W[m][next((k for k in("replica-behind","implementation-behind","not-ready","memory","no-idle-machine") if any(k in x for x in no)),"other")]+=1
        if re.search(m+r"[^\n]{0,300}w1 0:0",t): W[m]["named w1"]+=1
print(sys.argv[1],"to",sys.argv[2],"jobs",jobs)
for m in sorted(W): print(" ",m,dict(W[m]))

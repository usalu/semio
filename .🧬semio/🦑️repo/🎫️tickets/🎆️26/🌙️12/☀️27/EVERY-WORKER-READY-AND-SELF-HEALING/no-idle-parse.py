"""Splits the hub's fleet-run logs of today into jobs and refusals. Arguments: begin end (HH:MM local) and output json path."""
import calendar,collections,json,os,re,sys,time
R="/Users/ueli/Documents/semio/.cache/f/runs/";day=time.strftime("%Y-%m-%d ")
a,b=(time.mktime(time.strptime(day+x,"%Y-%m-%d %H:%M")) for x in sys.argv[1:3]);out=[]
for d in sorted(os.listdir(R)):
    try: at=calendar.timegm(time.strptime(d[:15],"%Y%m%dT%H%M%S"))
    except ValueError: continue
    if not a<=at<b: continue
    try: t=open(R+d+"/output.log",errors="replace").read();r=json.load(open(R+d+"/run.json"))
    except (OSError,ValueError): continue
    cmd=r.get("command","")
    acc=re.findall(r"accepted by (g1-m\d\d)",t)
    dec=re.findall(r"^(g1-m\d\d|any): declined \((.*)\)\s*$",t,re.M)
    if not acc and not dec and "fleet run" not in cmd: continue
    on=re.search(r"--on[= ](\S+)",cmd)
    faults=[]
    for line in t.splitlines():
        if line.startswith('{"version":1') and '"kind":"fault"' in line:
            try: faults.append(json.loads(line)["fault"])
            except ValueError: faults.append({"code":"?","en":line[:1500]})
    out.append(dict(id=d,at=at,end=r.get("finishedAtMs",0)/1000,cmd=cmd[:250],on=on.group(1) if on else "",exit=r.get("exitCode"),acc=acc,dec=dec,faults=faults,
      lines=[l[:700] for l in t.splitlines() if re.search(r"declined|no worker|accepted by|queue|candidates|refused|claimed|bounced|no Ready|ready",l)][:60]))
json.dump(out,open(sys.argv[3],"w"));print(len(out))

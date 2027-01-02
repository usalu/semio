"""⏱️ Keeps every slow round of one Mac's sync with the milliseconds of each step, as its own service log tells them: one `log` question every 40 minutes, because the log reaches back only about 75. A gap between two questions is written as a row of its own. Usage: rounds-of.py <g1-m01> <hours> <out.tsv>"""
import json,os,re,subprocess,sys,time
from datetime import datetime,timezone
m,hours,out=sys.argv[1:4];end=time.time()+float(hours)*3600;K=["watch","publish","hot","walk","follow","git","step","supervise","persist","health","status","fleet"]
if not os.path.exists(out):open(out,"w").write("end of round\tround ms\t"+"\t".join(K)+"\n")
last="";newest=""
for l in open(out):
    if re.match(r"2\d{3}-",l):last=l.split("\t")[0]
local=lambda u:datetime.strptime(u,"%Y-%m-%dT%H:%M:%S").replace(tzinfo=timezone.utc).astimezone().strftime("%Y-%m-%d %H:%M:%S")
while time.time()<end:
    try:
        q=subprocess.run(["repo","fleet","mesh","call",m,"log","--json"],capture_output=True,text=True,timeout=90,env={**os.environ,"SEMIO_LANGUAGE":"en"}).stdout
        r=json.JSONDecoder().raw_decode(q[q.find('{"ok"'):])[0]["result"];T=[str(x) for f in r["files"] if f["name"]=="service" for x in f["tail"]];R=[]
        for l in T:
            t=re.search(r"took (\d+) ms: ([^\"]*)",l)
            if t and re.match(r"\d{4}-\d\d-\d\dT",l):
                laps=dict(re.findall(r"(\w+)=(\d+)",t[2]));R.append([local(l[:19]),t[1]]+[laps.get(k,"") for k in K])
        first=local(T[0][:19])
        with open(out,"a") as h:
            if newest and first>newest:h.write(f"gap\t{newest} to {first}\n")
            for row in R:
                if row[0]>last:h.write("\t".join(row)+"\n");last=row[0]
        newest=local(T[-1][:19])
    except (OSError,ValueError,KeyError,IndexError,subprocess.TimeoutExpired) as e:open(out,"a").write(time.strftime("no answer\t%Y-%m-%d %H:%M:%S\t")+type(e).__name__+"\n")
    if time.time()+2400>end:break
    time.sleep(2400)

"""📊️ Peak resident memory of the measured process per phase: table.py <samples.tsv> <log>."""
import json,sys
samples=[tuple(map(float,line.split())) for line in open(sys.argv[1])]
log=open(sys.argv[2],encoding="utf-8").read()
_,label,pid,origin=next(l for l in log.splitlines() if l.startswith("[origin]")).split()
pid,origin=int(pid),float(origin)
mine=[(t,r/1024) for t,p,r in samples if p==pid]
start=log.index('{"version":1,"unit":"ms"') if '{"version":1,"unit":"ms"' in log else log.index('{\n')
report=json.JSONDecoder().raw_decode(log[start:])[0]
others={}
for t,p,r in samples:
    if p!=pid:others[int(p)]=max(others.get(int(p),0),r/1024)
print("process peak MB %.0f (samples %d); largest other process MB %.0f"%(max(r for _,r in mine),len(mine),max(others.values(),default=0)))
print("phase\tstart_s\tduration_s\tpeak_MB")
for row in report["rows"]:
    a,b=origin+row["start"],origin+row["start"]+row["duration"]
    inside=[r for t,r in mine if a<=t<=b]
    if row["duration"]>200:print("%s%s\t%.1f\t%.1f\t%s"%("  "*row["depth"],row["phase"],row["start"]/1000,row["duration"]/1000,"%.0f"%max(inside) if inside else "-"))

"""📉️ The memory of one Mac after a restart, minute by minute, from what it publishes (`host.json`, `memory.json`): swap, pressure, `fseventsd` (whole when the guard lists it from 4 GB on, else the part in memory when among the largest), the sync program, the AI app, programs that are not ours, free disk. One line of tab-separated values per minute; asks no Mac. Usage: memory-curve.py <m21> <hours> <out.tsv>"""
import json,os,sys,time
m,hours,out=sys.argv[1:4];S=f"/Users/Shared/semio-store/v1/origins/g1-{m}/";end=time.time()+float(hours)*3600;last=None
if not os.path.exists(out):open(out,"w").write("time\tswap MB\tpressure\tavailable MB\tfseventsd whole MB\tfseventsd in memory MB\tsync MB\tChatGPT MB\tits programs\tnot ours MB\tnot ours programs\tfree GiB\n")
while time.time()<end:
    try:
        h=json.load(open(S+"host.json"));d=json.load(open(S+"memory.json"));o={x["command"]:x for x in d.get("others") or []};g=lambda k,f="megabytes":next((x[f] for c,x in o.items() if k in c),"");w=next((x["megabytes"] for x in d.get("daemons") or [] if x["name"]=="fseventsd"),"");f=d.get("foreign") or {}
        if h["atMs"]!=last:
            last=h["atMs"];open(out,"a").write("\t".join(map(str,[time.strftime("%d.%m. %T",time.localtime(h["atMs"]/1000)),h["memory"]["swapUsedMegabytes"],h["memory"]["pressure"],h["memory"]["availableMegabytes"],w,g("fseventsd"),g("role replica"),g("ChatGPT"),g("ChatGPT","processes"),f.get("megabytes",""),f.get("processes",""),round(h["disk"]["freeBytes"]/2**30,1)]))+"\n")
    except (OSError,ValueError,KeyError):pass
    time.sleep(60)

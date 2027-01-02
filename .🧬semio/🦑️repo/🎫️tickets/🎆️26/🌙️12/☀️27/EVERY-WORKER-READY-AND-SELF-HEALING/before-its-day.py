"""📓️ The before for the day of the new sync program on one Mac: every quarter of an hour swap, pressure, available memory and free disk (`host.json`), the sync's step, its last round and start (`activity.json`), its ground (`attest.json`), its own entries in the last quarter of an hour, and how often it sent over a newer text since the start of this record. Store only, asks no Mac. Usage: before-its-day.py <m01> <hours> <out.tsv>"""
import glob,importlib.util,json,os,sys,time
H=os.path.dirname(os.path.abspath(__file__));s=importlib.util.spec_from_file_location("o",H+"/sent-over-newer.py");o=importlib.util.module_from_spec(s);s.loader.exec_module(o)
m,hours,out=sys.argv[1:4];S=f"/Users/Shared/semio-store/v1/origins/g1-{m}/";end=time.time()+float(hours)*3600;at={};heads={};o.judge(o.take(at),heads);over=0;rd=lambda f:json.load(open(S+f));clock=lambda ms:time.strftime("%d.%m. %T",time.localtime(ms/1000)) if ms else ""
if not os.path.exists(out):open(out,"w").write("time\tswap MB\tpressure\tavailable MB\tfree GiB\trecord age s\tstep\tlast round s\tsync since\tground\town entries in 15 min\tsent over newer so far\n")
while time.time()<end:
    try:
        R=o.take(at);over+=sum(c[1]=="g1-"+m for c in o.judge(R,heads));h=rd("host.json");a=rd("activity.json");x=rd("attest.json")
        open(out,"a").write("\t".join(map(str,[time.strftime("%d.%m. %T"),h["memory"]["swapUsedMegabytes"],h["memory"]["pressure"],h["memory"]["availableMegabytes"],round(h["disk"]["freeBytes"]/2**30,1),round(time.time()-h["atMs"]/1000),a.get("stage"),round((a.get("turnMs") or 0)/1000),clock(a.get("startedMs")),x.get("publishGround"),sum(r[4]=="g1-"+m for r in R),over]))+"\n")
    except (OSError,ValueError,KeyError):open(out,"a").write(time.strftime("%d.%m. %T")+"\tno figures\n")
    time.sleep(900)

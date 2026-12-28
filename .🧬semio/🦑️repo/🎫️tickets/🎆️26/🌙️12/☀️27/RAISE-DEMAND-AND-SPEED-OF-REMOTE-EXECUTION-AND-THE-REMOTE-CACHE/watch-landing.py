"""👁️ One snapshot for the hour before and after a landing, read only: what the scheduler gave each machine (counters file), its last summary, what each image of the checkout really takes. (The hub runs no `dev mcp stdio` server, so those are measured on the workers by worker-readiness.) With an older snapshot as second argument it prints the difference per minute. Usage, from the checkout root: python3 -I watch-landing.py <file to write> [older file]"""
import glob,json,os,re,sys,time
counters=json.load(open(".cache/f/sidecars/build-scheduler.counters.json"))["groups"];log=open(".cache/f/sidecars/build-scheduler.log",errors="replace").read()[-400000:]
now={"at":time.time(),"given":{k[8:]:v.get("offloadedIn",0) for k,v in counters.items() if k.startswith("offload.")},"refused":sum(v.get("refused",0) for k,v in counters.items() if k.startswith("offload.")),
 "summary":(re.findall(r"scheduler summary: (.*)",log) or [""])[-1],"images":{p[9:-10]:os.stat(p).st_blocks*512 for p in glob.glob(".cache/b/*/fixed.dmg")},"free":os.statvfs(".").f_bavail*os.statvfs(".").f_frsize}
json.dump(now,open(sys.argv[1],"w"),indent=1);print(time.strftime("%H:%M:%S"),"free GiB",round(now["free"]/2**30,1),"| images MB",{k:round(v/1e6) for k,v in sorted(now["images"].items())})
print("summary:",now["summary"][:230])
if len(sys.argv)>2:
    old=json.load(open(sys.argv[2]));m=(now["at"]-old["at"])/60;d={k:v-old["given"].get(k,0) for k,v in now["given"].items()}
    print(f"over {m:.0f} min: steps given {sum(d.values())} ({sum(d.values())/m:.1f}/min), refusals {now['refused']-old['refused']};",{k:v for k,v in sorted(d.items(),key=lambda x:-x[1]) if v})
    print("unchanged:",[k for k,v in sorted(d.items()) if not v])
    print("images, change in MB:",{k:round((v-old["images"].get(k,0))/1e6) for k,v in sorted(now["images"].items()) if abs(v-old["images"].get(k,0))>1e6} or "none")

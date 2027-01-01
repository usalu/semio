"""⚖️ Measures what runs on this hub during a window, by CPU time: reads the process table twice and sums the difference by group, so that the cost of carried jobs on the hub can be told from everybody else's. Starts only `ps`. Usage: python3 -I hub-cost.py <seconds>"""
import collections,re,subprocess,sys,time
G=[("watchers of remote-exec",r"rce-watch/"),("client of a carried job",r"cargo carried|fleet run|carried"),("scheduler",r"build-scheduler|role scheduler|scheduler/"),("shared store",r"build-cache|cache/.*serve|role cache"),("graph",r"project-node|/🕸️graph/"),("replica",r"replica run|role replica"),("light tests",r"light-keeper|bun test|\.test\.ts"),("typecheck",r"tsgo|tsc\b|typecheck"),("rust",r"rustc|cargo|clippy"),("claude",r"claude|Claude"),("spotlight, file events",r"mds|fseventsd|mdworker")]
def read():
    d={}
    for l in subprocess.run(["ps","-axo","pid=,lstart=,time=,command="],capture_output=True,text=True,errors="replace").stdout.split("\n"):
        m=re.match(r"\s*(\d+)\s+(\S+ +\S+ +\d+ [\d:]+ \d+)\s+(?:(\d+)-)?([\d:.]+)\s+(.*)",l)
        if m:
            s=0
            for p in m[4].split(":"):s=s*60+float(p)
            d[(m[1],m[2])]=(s+86400*int(m[3] or 0),m[5])
    return d
w=float(sys.argv[1]);a=read();t=time.time();time.sleep(w);b=read();w=time.time()-t;c=collections.Counter();e=collections.defaultdict(collections.Counter)
for k,(s,x) in b.items():
    u=s-(a[k][0] if k in a else 0)
    if u>0:
        g=next((n for n,r in G if re.search(r,x)),"other");c[g]+=u;e[g][re.sub(r"/Applications/Xcode.*?MacOS/Python|/Users/ueli","",x)[:110]]+=u
print(f"{w:.0f} s, cores in use {sum(c.values())/w:.1f} (short-lived processes between the two looks are missing)")
for g,u in c.most_common():print(f"{u/w:6.2f} cores  {g}");[print(f"        {y/w:5.2f} {x}") for x,y in e[g].most_common(2)]

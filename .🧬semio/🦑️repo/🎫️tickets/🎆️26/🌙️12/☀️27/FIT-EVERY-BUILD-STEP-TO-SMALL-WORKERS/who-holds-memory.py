"""🧠 Which process trees hold the memory of this Mac, by footprint (what the system charges, compressed and swapped parts included). Reads only. Processes of root are not readable and are listed by resident size."""
import collections,ctypes,re,subprocess
lib=ctypes.CDLL("/usr/lib/libproc.dylib")
class U(ctypes.Structure):_fields_=[("uuid",ctypes.c_uint8*16)]+[(n,ctypes.c_uint64) for n in("ut","st","iw","pw","pageins","wired","rss","foot","start","exit")]+[("rest",ctypes.c_uint64*40)]
def foot(pid):
    u=U()
    return u.foot if lib.proc_pid_rusage(pid,2,ctypes.byref(u))==0 else None
P={}
for l in subprocess.run(["ps","-Ao","pid=,ppid=,stat=,etime=,rss=,command="],capture_output=True,text=True,errors="replace").stdout.splitlines():
    a=l.split(None,5)
    if len(a)<6:continue
    pid=int(a[0]);f=foot(pid);P[pid]=dict(pp=int(a[1]),st=a[2],age=a[3],mb=(f if f is not None else int(a[4])*1024)/2**20,seen=f is not None,c=a[5])
kids=collections.defaultdict(list)
for p,r in P.items():kids[r["pp"]].append(p)
def tree(p,s=None):
    s=s if s is not None else set()
    if p in s or p not in P:return s
    s.add(p)
    for k in kids[p]:tree(k,s)
    return s
def kind(c):
    for n,x in(("claude session",r"claude\.app/Contents/MacOS/claude"),("app window",r"Claude Helper \(Renderer\)"),("app gpu",r"type=gpu"),("app helper",r"Claude Helper|Claude\.app"),("repo mcp",r"repo mcp"),("fsmonitor",r"fsmonitor--daemon"),("node",r"\bnode\b"),("bun",r"/bun\b"),("python",r"[Pp]ython"),("shell",r"^(/bin/)?(zsh|sh|bash)|/bin/zsh")):
        if re.search(x,c):return n
    return"other: "+re.sub(r".*/","",c.split(" -")[0])[:36]
def short(c):return re.sub(r"/Users/ueli/","~/",c)[:150]
total=sum(r["mb"] for r in P.values());print(f"{len(P)} processes, {total/1024:.1f} GB, zombies {sum(r['st'].startswith('Z') for r in P.values())}")
for name,rx in(("CLAUDE APP",r"^/Applications/Claude\.app/Contents/MacOS/Claude( |$)"),("FLEET HOST",r"SemioFleetHost\.app/Contents/MacOS/")):
    for root in [p for p,r in P.items() if re.search(rx,r["c"]) and not re.search(rx,P.get(r["pp"],{"c":""})["c"])]:
        t=tree(root);k=collections.defaultdict(lambda:[0,0.0])
        for p in t:k[kind(P[p]["c"])][0]+=1;k[kind(P[p]["c"])][1]+=P[p]["mb"]
        print(f"\n== {name} pid {root}, age {P[root]['age']}: {len(t)} processes, {sum(P[p]['mb'] for p in t)/1024:.1f} GB")
        for n,(c,m) in sorted(k.items(),key=lambda x:-x[1][1])[:12]:print(f"   {m:7.0f} MB {c:4d} x {n}")
        print("   the largest:")
        for p in sorted(t,key=lambda p:-P[p]["mb"])[:14]:print(f"   {P[p]['mb']:7.0f} MB pid {p} age {P[p]['age']} {short(P[p]['c'])}")
print("\n== git fsmonitor daemons")
for p,r in sorted(P.items(),key=lambda x:-x[1]["mb"]):
    if "fsmonitor--daemon" in r["c"]:
        w=subprocess.run(["lsof","-a","-p",str(p),"-d","cwd","-Fn"],capture_output=True,text=True).stdout.split("\nn")[-1].strip();print(f"   {r['mb']:7.0f} MB pid {p} age {r['age']} parent {r['pp']} in {w[-100:]}")
print("\n== orphans (parent 1) of our programs, older than an hour, from 20 MB")
for p,r in sorted(P.items(),key=lambda x:-x[1]["mb"]):
    if r["pp"]==1 and r["mb"]>=20 and re.search(r"semio|/bun|repo |node ",r["c"]) and (r["age"].count(":")==2):print(f"   {r['mb']:7.0f} MB with children {sum(P[q]['mb'] for q in tree(p)):7.0f} MB pid {p} age {r['age']} {short(r['c'])}")
print("\n== largest of all")
for p,r in sorted(P.items(),key=lambda x:-x[1]["mb"])[:12]:print(f"   {r['mb']:7.0f} MB{'' if r['seen'] else ' (resident only)'} pid {p} age {r['age']} {short(r['c'])}")

"""🌡️ What the load of this Mac is made of, over some seconds, reading only and without special rights: every process seen to begin (looked for 25 times a second through libproc) with its starter and arguments, the processor time and system calls of every program between two looks of `top`, and the requests the NFS server answered. Arguments are cut and only counted by program and script name. usage: python3 -I hub-load-by-delta.py [seconds, default 120] [<json file for the rows>]"""
import collections,ctypes,json,os,re,struct,subprocess,sys,threading,time
S=int(sys.argv[1]) if len(sys.argv)>1 else 120;lib=ctypes.CDLL("/usr/lib/libproc.dylib");libc=ctypes.CDLL(None)
def pids():
    b=(ctypes.c_int*8192)();n=lib.proc_listallpids(b,ctypes.sizeof(b));return set(b[:n])
def info(pid):
    b=ctypes.create_string_buffer(136)
    if lib.proc_pidinfo(pid,3,0,b,136)<136:return None
    f=struct.unpack_from("<12I",b.raw);return f[4],b.raw[48:64].split(b"\0")[0].decode(errors="replace")
def args(pid):
    m=(ctypes.c_int*3)(1,49,pid);n=ctypes.c_size_t(65536);b=ctypes.create_string_buffer(65536)
    if libc.sysctl(m,3,b,ctypes.byref(n),None,0):return ""
    r=b.raw[:n.value];c=struct.unpack_from("<i",r)[0];p=r[4:].split(b"\0",1);return " ".join(x.decode(errors="replace") for x in p[1].lstrip(b"\0").split(b"\0")[:c]) if len(p)>1 else ""
def name(pid,comm,line):
    w=line.split();b=os.path.basename(w[0]) if w else comm;s=next((x for x in re.findall(r"(\S+\.(?:ts|mjs|js|py|sh))(?:\s|$)",line)),"")
    if b in("git",):
        rest=[x for x in w[1:] if not x.startswith("-") and "=" not in x and "/" not in x];return "git "+(rest[0] if rest else "")
    role=re.search(r"--semio-role=(\S+)",line);return b+(" role:"+role[1] if role else " "+"/".join(s.split("/")[-3:]) if s else "")
def top():
    t=subprocess.run(["top","-l","2","-s",str(S),"-n","4000","-stats","pid,cpu,csw,sysbsd,sysmach,faults,command"],capture_output=True,text=True,errors="replace").stdout;tops.append(t)
def nfs():return {k:int(v) for k,v in zip(*[iter(re.findall(r"[A-Za-z]+|\d+",""))]*2)} or subprocess.run(["nfsstat","-s"],capture_output=True,text=True).stdout
tops=[];n0=nfs();load=os.getloadavg();th=threading.Thread(target=top);th.start();known=pids();who={p:(name(p,(info(p) or (0,"?"))[1],args(p)),(info(p) or (0,"?"))[0]) for p in known};end=time.time()+S;new=[];last0=subprocess.Popen(["/usr/bin/true"]);last0.wait()
while time.time()<end:
    now=pids()
    for p in now-known:
        i=info(p)
        if i:who[p]=(name(p,i[1],args(p)),i[0]);new.append(p)
    known=now;time.sleep(.04)
last1=subprocess.Popen(["/usr/bin/true"]);last1.wait();th.join();n1=nfs()
turn=(last1.pid-last0.pid)%99999
def line(p,d=3):
    out=[]
    while p in who and len(out)<d:out.append(who[p][0]);p=who[p][1]
    return " < ".join(out)
print(time.strftime("%H:%M:%S"),f"{S} s, load before {load[0]:.0f}/{load[1]:.0f}, after {os.getloadavg()[0]:.0f} | process numbers given out {turn} = {turn/S:.1f}/s, of these seen {len(new)}")
print("\n== new processes by program");[print(f"{n:6} {n/S:6.2f}/s  {k[:110]}") for k,n in collections.Counter(who[p][0] for p in new).most_common(30)]
print("\n== by starter");[print(f"{n:6} {n/S:6.2f}/s  {k[:150]}") for k,n in collections.Counter(line(who[p][1],3) for p in new).most_common(30)]
last=tops[0].split("Processes:")[-1];print("\n==",re.search(r"CPU usage.*",last)[0]);rows=[]
for l in last.splitlines():
    w=l.split(None,6)
    if len(w)==7 and w[0].rstrip("*").isdigit():
        g=lambda x:float(re.sub(r"[^\d.]","",x) or 0);p=int(w[0].rstrip("*"));rows.append((g(w[1]),who.get(p,(w[6],0))[0],p))
acc=collections.defaultdict(lambda:[0,0])
for c,n,p in rows:acc[n][0]+=c;acc[n][1]+=1
print("== processor (100 = one core), programs alive at the end");[print(f"{c:7.1f} {n:4}x {k[:110]}") for k,(c,n) in sorted(acc.items(),key=lambda x:-x[1][0])[:40]];print("sum",round(sum(r[0] for r in rows)))
def calls(t):
    d={}
    for h,v in zip(*[iter([l for l in t.splitlines() if l.strip()])]*2) if False else []:pass
    L=t.splitlines()
    for i,l in enumerate(L[:-1]):
        h,v=l.split(),L[i+1].split()
        if h and len(h)==len(v) and all(x.isdigit() for x in v) and not any(x.isdigit() for x in h):d.update({(i,a):int(b) for a,b in zip(h,v)})
    return d
a,b=calls(n0),calls(n1);d=sorted(((b[k]-a.get(k,0),k[1]) for k in b if b[k]-a.get(k,0)>S/10),reverse=True);print("\n== NFS server, requests a second:",", ".join(f"{k} {v/S:.0f}" for v,k in d[:14]) or n1[:300])
if len(sys.argv)>2:json.dump({"at":time.time(),"seconds":S,"turn":turn,"new":collections.Counter(line(p,4) for p in new).most_common(400),"cpu":{k:v for k,v in acc.items()}},open(sys.argv[2],"w"),ensure_ascii=False)

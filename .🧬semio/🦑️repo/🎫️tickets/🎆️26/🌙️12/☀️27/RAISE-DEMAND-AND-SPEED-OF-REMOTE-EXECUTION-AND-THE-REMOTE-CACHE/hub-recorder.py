"""⏺️ One line a second about the hub until the given hour, to name what makes several processes stand still at once: how long a small write with fsync on the data volume, a listing there and a file state in the shared store take or have been hanging, processes in uninterruptible wait with the oldest one, swap, memory level, load, disk operations. The clock never touches the disk: probes, ps and the writing have threads of their own, so a standstill is recorded while it lasts.
Usage: python3 -I hub-recorder.py <folder outside the checkout> <hours>. Ring: two files of 4 MB. While the write hangs for more than a second, `writers.txt` gets the processes of this user that wrote most to the disk in the last three seconds (MB, pid, the first arguments of the command, never its environment) and every running git with its parent. Columns: time, late ms of the clock, write/list/store ms (>N = still hanging since N ms), U count, oldest U, swap used MB, memory level, load, disk KB/t tps MB/s."""
import collections,ctypes,os,re,struct,subprocess,sys,threading,time
D,END=sys.argv[1],time.time()+float(sys.argv[2])*3600
os.umask(0o077);C=ctypes.CDLL(None);P=ctypes.CDLL("/usr/lib/libproc.dylib");notes=collections.deque();lines=collections.deque();state={};io=["-"];us=[0,"-",0.0]
def ctl(name,size):
    b=ctypes.create_string_buffer(size);n=ctypes.c_size_t(size)
    return b.raw[:n.value] if C.sysctlbyname(name.encode(),b,ctypes.byref(n),None,ctypes.c_size_t(0))==0 else b""
def probe(name,work,pause):
    while time.time()<END:
        t=time.monotonic();state[name]=(t,None)
        try:work()
        except OSError:pass
        state[name]=(t,(time.monotonic()-t)*1000);time.sleep(pause)
def write():
    f=os.open(D+"/probe",os.O_WRONLY|os.O_CREAT|os.O_TRUNC,0o600)
    try:os.write(f,b"x"*512);os.fsync(f)
    finally:os.close(f)
def waiting():
    since={}
    while time.time()<END:
        t=time.time()
        try:o=subprocess.run(["/bin/ps","-axo","pid=,stat=,wchan=,ucomm="],capture_output=True,text=True,timeout=60).stdout
        except (OSError,subprocess.TimeoutExpired):continue
        now={}
        for l in o.split("\n"):
            p=l.split(None,3)
            if len(p)==4 and p[1].startswith("U"):now[p[0]]=(since.get(p[0],(t,))[0],p[2]+" "+p[3].strip()[:24])
        since=now;old=min(now.items(),key=lambda x:x[1][0],default=None)
        us[:]=[len(now),"-" if old is None else f"{old[0]} {old[1][1]} {t-old[1][0]:.0f}s",t];time.sleep(max(0.2,1-(time.time()-t)))
def moved():
    """For the process longest in a disk wait (4 s and more): the bytes it read from and wrote to the disk since the last look, so a stuck call and a busy reader can be told apart; into `waiters.txt`."""
    b=ctypes.create_string_buffer(400);last={}
    while time.time()<END:
        w=(us[1] if len(us)>1 else "-").split();n=int(w[-1][:-1]) if len(w)>2 and w[-1][:-1].isdigit() else 0
        if n<4:last={}
        elif w[0]!=last.get("pid") or n!=last.get("n"):
            k=int(w[0]);ok=P.proc_pid_rusage(k,2,b)==0;r,o=struct.unpack_from("QQ",b.raw,16+16*8) if ok else (0,0)
            if last.get("pid")!=w[0]:
                s=ctypes.create_string_buffer(65536);size=ctypes.c_size_t(65536);mib=(ctypes.c_int*3)(1,49,k);last={}
                if C.sysctl(mib,3,s,ctypes.byref(size),None,ctypes.c_size_t(0))==0:
                    x=[y.decode("utf8","replace") for y in s.raw[4:size.value].split(b"\0") if y][1:1+struct.unpack_from("i",s.raw)[0]];last["name"]=" ".join(y[-60:] for y in x[:80] if "=" not in y and y!="-c")[:260]
            said=f"read {(r-last['r'])/1e6:.1f} wrote {(o-last['o'])/1e6:.1f} MB" if ok and "r" in last else "first look" if ok else "not ours"
            last.update(pid=w[0],n=n,r=r,o=o)
            try:
                with open(D+"/waiters.txt","a") as h:h.write(time.strftime("%H:%M:%S")+f"\t{n}s\t{w[0]}\t{said}\t{last.get('name','?')}\n")
            except OSError:pass
        time.sleep(0.5)
def written():
    """Bytes each process has written to the disk so far, asked of the kernel (`proc_pid_rusage`), without starting a program."""
    pids=(ctypes.c_int*4096)();n=P.proc_listallpids(pids,ctypes.sizeof(pids));b=ctypes.create_string_buffer(400);out={}
    for pid in pids[:max(0,n)]:
        if P.proc_pid_rusage(pid,2,b)==0:out[pid]=struct.unpack_from("Q",b.raw,16+17*8)[0]
    return out
def writers():
    past=collections.deque(maxlen=4);said=0
    while time.time()<END:
        t=time.time();now=written();past.append(now);r=state.get("write");hang=(time.monotonic()-r[0])*1000 if r and r[1] is None else 0
        if hang>1000 and len(past)>1:
            old=past[0];top=sorted(((v-old.get(k,v),k) for k,v in now.items()),reverse=True)[:5];names={}
            called=ctypes.create_string_buffer(4096);info=ctypes.create_string_buffer(136);gits={}
            for k in now:
                if P.proc_pidpath(k,called,4096)>0 and called.value.rsplit(b"/",1)[-1].startswith(b"git"):gits[k]=struct.unpack_from("I",info.raw,16)[0] if P.proc_pidinfo(k,3,ctypes.c_uint64(0),info,136)==136 else 0
            for k in dict.fromkeys([k for _,k in top]+list(gits)[:12]+list(gits.values())[:12]):
                a=ctypes.create_string_buffer(4096);n=P.proc_pidpath(k,a,4096);names[k]=a.value.decode("utf8","replace")[-60:] if n>0 else "?"
                b=ctypes.create_string_buffer(65536);size=ctypes.c_size_t(65536);mib=(ctypes.c_int*3)(1,49,k)
                if C.sysctl(mib,3,b,ctypes.byref(size),None,ctypes.c_size_t(0))==0:
                    count=struct.unpack_from("i",b.raw)[0];x=[s.decode("utf8","replace") for s in b.raw[4:size.value].split(b"\0") if s][1:1+count];names[k]=" ".join(s[-70:] for s in [y for y in x[:80] if "=" not in y and y!="-c"][:7])[:200]
            notes.append(time.strftime("%H:%M:%S")+f" hanging {hang:.0f} ms | "+" | ".join(f"{d/1e6:.1f} MB {k} {names[k]}" for d,k in top)+"".join(f" | git {k} {names[k]} << {gits[k]} {names.get(gits[k],str())[-70:]}" for k in list(gits)[:12]))
        time.sleep(max(0.2,1-(time.time()-t)))
def disk():
    p=subprocess.Popen(["/usr/sbin/iostat","-d","-w","1","disk0"],stdout=subprocess.PIPE,text=True)
    for l in p.stdout:
        if re.match(r"\s*[\d.]+\s",l):io[0]=" ".join(l.split())
        if time.time()>=END:p.terminate();break
def save():
    path=D+"/now.txt"
    while time.time()<END+3:
        time.sleep(5);out=[]
        while lines:out.append(lines.popleft())
        said=[]
        while notes:said.append(notes.popleft())
        if said:
            try:
                with open(D+"/writers.txt","a") as h:h.write("\n".join(said)+"\n")
            except OSError:pass
        if not out:continue
        try:
            with open(path,"a") as h:h.write("\n".join(out)+"\n")
            if os.stat(path).st_size>4<<20:os.replace(path,D+"/before.txt")
        except OSError:pass
for f,a in((probe,("write",write,1)),(probe,("list",lambda:os.listdir(os.path.expanduser("~/.cache/semio/cas/v1/o")),2)),(probe,("store",lambda:os.stat("/Users/Shared/semio-store/v1/origins"),1)),(waiting,()),(moved,()),(writers,()),(disk,()),(save,())):threading.Thread(target=f,args=a,daemon=True).start()
def shown(name):
    r=state.get(name)
    return "-" if r is None else f"{r[1]:.0f}" if r[1] is not None else f">{(time.monotonic()-r[0])*1000:.0f}"
due=time.monotonic()+1
while time.time()<END:
    time.sleep(max(0,due-time.monotonic()));late=(time.monotonic()-due)*1000;due=time.monotonic()+1
    swap=ctl("vm.swapusage",32);level=ctl("kern.memorystatus_level",4);age=time.time()-us[2]
    lines.append("\t".join((time.strftime("%H:%M:%S"),f"{late:.0f}",shown("write"),shown("list"),shown("store"),str(us[0]) if age<3 else f"{us[0]} (old {age:.0f}s)",us[1],str(struct.unpack("QQQ",swap[:24])[2]>>20) if len(swap)>=24 else "-",str(struct.unpack("i",level)[0]) if len(level)==4 else "-",f"{os.getloadavg()[0]:.0f}",io[0])))
time.sleep(6)

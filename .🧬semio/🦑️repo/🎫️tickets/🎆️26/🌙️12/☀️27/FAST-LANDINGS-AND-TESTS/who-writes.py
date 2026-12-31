#!/usr/bin/env python3
"""✍️ Who writes to the disk of this machine: the bytes every process of ours has written (proc_pid_rusage, `ri_diskio_byteswritten`) at two moments, the difference by program and stage or session, beside the change of free disk. A process that began or ended between the two counts with what was seen of it; ones that lived only in between are missed, so it looks every 2 s. Reads only. Usage: who-writes.py [seconds, default 60]"""
import collections,ctypes,os,re,subprocess,sys,time
lib=ctypes.CDLL("/usr/lib/libproc.dylib",use_errno=True);U=ctypes.c_uint64
class R(ctypes.Structure):_fields_=[("uuid",ctypes.c_uint8*16)]+[(f"f{i}",U) for i in range(16)]+[("read",U),("written",U)]+[(f"g{i}",U) for i in range(30)]
def table():
    out={}
    for l in subprocess.run(["ps","-axww","-o","pid=,uid=,command="],capture_output=True).stdout.decode("utf8","replace").split("\n"):
        m=re.match(r"\s*(\d+)\s+(\d+)\s+(.*)",l)
        if m and int(m[2])==os.getuid():
            r=R()
            if lib.proc_pid_rusage(int(m[1]),4,ctypes.byref(r))==0:out[int(m[1])]=(r.written,m[3])
    return out
def name(c):
    if re.search(r"replica run",c):return "sync (repo replica)"
    for k in("cargo","rustc","sccache","tsc","git ","would-promote.py","turn-mirror.py","trial-mirror.py","copies-clear-list.py","stage-types-7","parallel-stage-test","verify-pack","sync-margin","remote-cache","Virtualization","mds","Docker"):
        if k in c.split(" --")[0][:400]:return k.strip()
    return os.path.basename(c.split(" ")[0])[:30]+" "+" ".join(re.findall(r"[\w🧬️⌨️-]+\.(?:ts|js|mjs|py|sh)\b",c)[:1])
free=lambda:(lambda s:s.f_bavail*s.f_frsize)(os.statvfs(os.path.expanduser("~")))
span=float((sys.argv[1:] or ["60"])[0]);first=table();last=dict(first);f0=free();t0=time.time();known=dict(first);sum_=collections.Counter()
while time.time()-t0<span:
    time.sleep(2);now=table()
    for p,(w,c) in now.items():
        old=last.get(p);d=w-old[0] if old and w>=old[0] else (w if not old else 0)
        if d:sum_[name(c)]+=d
    last=now
dt=time.time()-t0;print(time.strftime("%T"),f"{dt:.0f} s; free disk {f0/2**30:.2f} -> {free()/2**30:.2f} GiB ({(free()-f0)/2**20:+.0f} MiB); written by our processes {sum(sum_.values())/2**20:.0f} MiB")
for n,b in sum_.most_common(14):print(f"{b/2**20:9.0f} MiB  {b/2**20/dt*60:8.0f} MiB/min  {n}")

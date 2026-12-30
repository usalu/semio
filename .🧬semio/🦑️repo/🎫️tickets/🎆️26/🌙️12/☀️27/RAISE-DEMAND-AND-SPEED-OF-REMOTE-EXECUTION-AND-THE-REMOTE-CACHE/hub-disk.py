# -*- coding: utf-8 -*-
"""💽️ One line a second about the physical disk of the hub, to name what starts a slow phase (few operations a second for many seconds): reads and writes apart, milliseconds per operation, free space of the data volume with its change, and the three processes of this user that read and wrote most in that second (MB, pid, program, first arguments; never the environment). Asks the kernel (`ioreg`, `proc_pid_rusage`); reads and changes nothing on the disk but its own log.
Usage: python3 -I hub-disk.py <folder outside the checkout> <hours>. Columns: time, read ops, read MB, read ms/op, write ops, write MB, write ms/op, free GiB, change MB, top readers, top writers."""
import ctypes,os,re,struct,subprocess,sys,time
os.umask(0o077);D,END=sys.argv[1],time.time()+float(sys.argv[2])*3600;C=ctypes.CDLL(None);P=ctypes.CDLL("/usr/lib/libproc.dylib");names={}
def disk():
    o=subprocess.run(["/usr/sbin/ioreg","-rc","IOBlockStorageDriver","-d1","-w0"],capture_output=True,text=True).stdout
    return max((dict((k,int(v)) for k,v in re.findall(r'"([A-Z][\w ]+\((?:Read|Write)\))"=(\d+)',l)) for l in o.split("\n") if '"Statistics"' in l),key=lambda d:d.get("Bytes (Read)",0))
def io():
    pids=(ctypes.c_int*4096)();n=P.proc_listallpids(pids,ctypes.sizeof(pids));b=ctypes.create_string_buffer(400)
    return {p:struct.unpack_from("QQ",b.raw,16+16*8) for p in pids[:max(0,n)] if P.proc_pid_rusage(p,2,b)==0}
def name(k):
    if k not in names:
        s=ctypes.create_string_buffer(65536);n=ctypes.c_size_t(65536);mib=(ctypes.c_int*3)(1,49,k);names[k]="?"
        if C.sysctl(mib,3,s,ctypes.byref(n),None,ctypes.c_size_t(0))==0:
            x=[y.decode("utf8","replace") for y in s.raw[4:n.value].split(b"\0") if y][1:1+struct.unpack_from("i",s.raw)[0]];names[k]=" ".join(y[-46:] for y in x[:60] if "=" not in y and y!="-c")[:150].replace("\t"," ")
    return names[k]
def free():s=os.statvfs("/System/Volumes/Data");return s.f_bavail*s.f_frsize
a,p,f=disk(),io(),free()
while time.time()<END:
    t=time.time();time.sleep(max(0.1,1-time.time()%1));b,q,g=disk(),io(),free();d={k:b[k]-a.get(k,0) for k in b};row=[time.strftime("%H:%M:%S")]
    for w in("Read","Write"):n=d[f"Operations ({w})"];row+=[str(n),f"{d[f'Bytes ({w})']/1e6:.1f}",f"{d[f'Total Time ({w})']/1e6/n:.2f}" if n else "-"]
    row+=[f"{g/2**30:.2f}",f"{(g-f)/1e6:+.0f}"]
    for i in(0,1):row.append(" | ".join(f"{x/1e6:.1f} {k} {name(k)}" for x,k in sorted(((v[i]-p.get(k,v)[i],k) for k,v in q.items()),reverse=True)[:3] if x>200000))
    with open(D+"/disk.tsv","a",encoding="utf8") as h:h.write("\t".join(row)+"\n")
    a,p,f=b,q,g

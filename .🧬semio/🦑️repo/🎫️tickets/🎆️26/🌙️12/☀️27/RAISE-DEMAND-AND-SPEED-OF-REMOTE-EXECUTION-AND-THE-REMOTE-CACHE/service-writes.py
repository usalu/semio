# -*- coding: utf-8 -*-
"""✍️ What the build cache and the scheduler of the hub write, beside what they had to do: logical and physical MB a second (`proc_pid_rusage`), cache reads and puts and the client counts in the same time. Read only. Usage from the checkout root: python3 -I service-writes.py <minutes>"""
import ctypes,json,os,struct,subprocess,sys,time
P=ctypes.CDLL("/usr/lib/libproc.dylib");C="/Users/ueli/Documents/semio/.cache/";K=C+"f/remote-cache-client/"
def pid(n):
    o=subprocess.run(["ps","-axo","pid=,etime=,command="],capture_output=True,text=True,errors="replace").stdout.splitlines();r=[l.split(None,2) for l in o if "remote-execution" in l and l.rstrip().endswith(" "+n) and "bun" in l]
    best=None
    for p,e,_ in r:
        b=ctypes.create_string_buffer(600)
        if P.proc_pid_rusage(int(p),4,b)==0:
            f=struct.unpack_from("35Q",b.raw,16)[7]
            if best is None or f>best[1]:best=(int(p),f)
    return best[0]
def io(p):b=ctypes.create_string_buffer(600);assert P.proc_pid_rusage(p,4,b)==0;q=struct.unpack_from("35Q",b.raw,16);return q[17]/1e6,q[27]/1e6
def srv():g=json.load(open(C+"b/p/m/fleet/cache-server/v1/counters.json"))["groups"];return g["cas"].get("hits",0),g["cas"].get("puts",0),g["ac"].get("hits",0)
cl=lambda:sum(os.path.getsize(K+f) for f in("cas-hits","cas-misses","ac-hits","ac-misses","cas-puts","ac-puts"))
N={n:pid(n) for n in("cache","scheduler")};a={n:io(p) for n,p in N.items()};s,c,t=srv(),cl(),time.time();time.sleep(float(sys.argv[1])*60);d=time.time()-t;b={n:io(p) for n,p in N.items()};z,y=srv(),cl()
print(time.strftime("%H:%M:%S",time.localtime(t)),f"{d/60:.1f} min",N)
for n in N:print(f"{n:10} logical {(b[n][1]-a[n][1])/d:6.2f} MB/s   to the disk {(b[n][0]-a[n][0])/d:6.2f} MB/s")
print(f"cache reads {(z[0]-s[0])/d:.0f}/s, puts {(z[1]-s[1])/d:.1f}/s, action hits {(z[2]-s[2])/d:.1f}/s; client counts of the hub {(y-c)/d:.0f}/s")
if z[0]>s[0]:print(f"cache: {1e6*(b['cache'][1]-a['cache'][1])/(z[0]-s[0]):.0f} bytes written logically per blob read")
if y>c:print(f"scheduler: {1e6*(b['scheduler'][1]-a['scheduler'][1])/(y-c):.0f} bytes per count of all processes")

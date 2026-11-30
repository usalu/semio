import subprocess,time,re,sys,os,json
out=sys.argv[1]; scratch=sys.argv[2]
end=time.time()+3000
def pids():
    r=subprocess.run(["ps","-eo","pid,args"],capture_output=True,text=True).stdout
    return [int(l.split()[0]) for l in r.splitlines() if "slice-pool" in l and "worker.ts" in l and "grep" not in l]
while time.time()<end:
    for pid in pids():
        f=f"{scratch}/s-{pid}.txt"
        subprocess.run(["sample",str(pid),"4","-file",f],capture_output=True)
        try: txt=open(f,errors="replace").read()
        except Exception: continue
        os.remove(f)
        sec=txt.split("Sort by top of stack, same collapsed (when >= 5):")[-1]
        tot={}
        for m in re.finditer(r"^\s+(\S+)\s+\(in ([^)]*)\)\s+(\d+)\s*$",sec,re.M):
            tot[m.group(1)]=tot.get(m.group(1),0)+int(m.group(3))
        allc=sum(tot.values()) or 1
        idle=sum(v for k,v in tot.items() if k in("__psynch_cvwait","__ulock_wait2","kevent64","__semwait_signal","mach_msg2_trap","__workq_kernreturn"))
        row={"t":time.strftime("%H:%M:%S"),"pid":pid,"busy":allc-idle,"getdirentries":tot.get("__getdirentries64",0),"open":tot.get("__openat_nocancel",0)+tot.get("__open_nocancel",0),"stat":tot.get("stat",0)+tot.get("lstat",0)+tot.get("fstat",0)+tot.get("__fstatat_nocancel",0),"read":tot.get("__read_nocancel",0)+tot.get("__pread_nocancel",0),"write":tot.get("__write_nocancel",0),"memmove":tot.get("_platform_memmove",0)}
        open(out,"a").write(json.dumps(row)+"\n")
    time.sleep(20)

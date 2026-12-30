import subprocess,sys,time,json
start=time.time()
p=subprocess.Popen([sys.argv[1],"--read-fleet","workers","/Volumes/semio-store",str(int(start*1000))]+sys.argv[2:],stdout=subprocess.PIPE,stdin=subprocess.DEVNULL,text=True)
for line in p.stdout:
    m=json.loads(line)
    name=m.get("origin") or m.get("row",{}).get("origin","")
    print(f"{time.time()-start:7.3f} {m['type']} {name} {m.get('complete','')}",flush=True)
print(f"{time.time()-start:7.3f} exit {p.wait()}")

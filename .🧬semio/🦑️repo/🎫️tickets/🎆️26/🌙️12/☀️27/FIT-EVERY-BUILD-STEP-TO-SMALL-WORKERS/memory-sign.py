"""🧠️ How hard the hub works only to make room in memory: pages compressed plus decompressed a second (`vm_stat`, counters since the start of the machine, two looks apart). memory-sign.py [seconds between the looks, 20] [looks, 1] prints one line each.
Measured on the hub, 1 January 2027: 100,271 while the whole graph read ran with about eight helpers (09:46), 1,218 two minutes after its end."""
import subprocess,sys,time
def pages():
    rows=dict(l.split(":") for l in subprocess.run(["vm_stat"],capture_output=True,text=True,check=True).stdout.splitlines()[1:] if ":" in l)
    return sum(int(rows[k].strip().rstrip(".")) for k in("Compressions","Decompressions"))
def rate(seconds=20):
    a,t=pages(),time.time();time.sleep(seconds);return round((pages()-a)/(time.time()-t))
if __name__=="__main__":
    for _ in range(int(sys.argv[2]) if len(sys.argv)>2 else 1):print(time.strftime("%T"),rate(float(sys.argv[1]) if len(sys.argv)>1 else 20),"pages a second",flush=True)

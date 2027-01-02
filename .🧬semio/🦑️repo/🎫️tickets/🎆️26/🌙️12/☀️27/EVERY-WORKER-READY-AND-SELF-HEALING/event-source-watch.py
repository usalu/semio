"""👂️ Writes down each change of the published `eventSource` of some Macs (live or dead, since when, misses), read every ten seconds from `attest.json` in the store, and every ten minutes how much of the time each was dead. Asks no Mac. It rings for nothing; it is the before and after of a restart of `fseventsd`. Usage: event-source-watch.py <hours> <log> <m01> …"""
import json,sys,time
end=time.time()+float(sys.argv[1])*3600;M=sys.argv[3:];last={};seen={m:[0,0,0] for m in M};told=time.time()
def say(*x):
    with open(sys.argv[2],"a") as h:print(time.strftime("%d. %T"),*x,file=h)
say("watching",M)
while time.time()<end:
    for m in M:
        try:e=json.load(open(f"/Users/Shared/semio-store/v1/origins/g1-{m}/attest.json"))["eventSource"]
        except Exception:continue
        seen[m][0]+=1;seen[m][1]+=e["state"]=="dead";k=(e["state"],e["sinceMs"])
        if last.get(m)!=k:
            if m in last:seen[m][2]+=1
            last[m]=k;say(m,e["state"],"since",time.strftime("%d.%m. %T",time.localtime(e["sinceMs"]/1000)),"misses",e["misses"])
    if time.time()-told>=600:
        told=time.time();say("ten minutes:"," | ".join(f"{m} dead {100*d//max(n,1)} % changes {c}" for m,(n,d,c) in seen.items()));seen={m:[0,0,0] for m in M}
    time.sleep(10)

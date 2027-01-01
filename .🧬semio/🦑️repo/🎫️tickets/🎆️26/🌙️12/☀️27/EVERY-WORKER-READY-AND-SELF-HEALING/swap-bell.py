"""🫧️ Watches memory and swap of some Macs by their published `host.json` (the sync writes it, also while it is switched off and without an agent): one line per Mac every half hour into the log, and RING, then the end, when the swap in use stays above <MB> for three minutes or a record is older than ten minutes. Asks nothing on the Macs. Usage: swap-bell.py <MB> <hours> <log> <g1-m22>…"""
import json,sys,time
lim,end,log,M=float(sys.argv[1]),time.time()+float(sys.argv[2])*3600,sys.argv[3],sys.argv[4:];over={};last=0;said=False
def say(t):
    open(log,"a",encoding="utf8").write(t+"\n");print(t,flush=True)
while time.time()<end and not said:
    line=time.time()-last>=1800
    if line:last=time.time()
    for m in M:
        try:h=json.load(open("/Users/Shared/semio-store/v1/origins/"+m+"/host.json"));x=h["memory"];age=time.time()-h["atMs"]/1000
        except(OSError,ValueError,KeyError):continue
        t=f"{time.strftime('%d. %T')} {m} available {x['availableMegabytes']} MB, {x['pressure']}, swap {x['swapUsedMegabytes']} MB, compressed {x['compressedMegabytes']} MB, load {h['cpu']['load'][0]}, free disk {h['disk']['freeBytes']/2**30:.1f} GiB"
        if line:say(t)
        if x["swapUsedMegabytes"]>lim:over.setdefault(m,time.time())
        else:over.pop(m,None)
        if m in over and time.time()-over[m]>=180 or age>600:say("RING "+t+f", record {age:.0f} s old");said=True
    time.sleep(20)

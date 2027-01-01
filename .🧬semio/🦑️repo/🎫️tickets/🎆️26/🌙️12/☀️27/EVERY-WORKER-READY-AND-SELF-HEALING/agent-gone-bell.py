"""🛰️ Rings when the build agent of a Mac whose sync is switched off is gone: its role in `sidecars.json` has had no process for two minutes, and with the sync off the supervisor starts none again. Reads one record per Mac every 30 seconds, asks nothing there. Ends at the first ring. Usage: agent-gone-bell.py <hours> <g1-m03>…"""
import json,sys,time
end=time.time()+float(sys.argv[1])*3600;gone={}
while time.time()<end:
    for m in sys.argv[2:]:
        try:s=json.load(open("/Users/Shared/semio-store/v1/origins/"+m+"/sidecars.json"));r=next(x for x in s["roles"] if x["name"]=="build-agent")
        except(OSError,ValueError,StopIteration):continue
        if r["pid"] is None:
            gone.setdefault(m,time.time())
            if time.time()-gone[m]>=120:print(time.strftime("%d. %T"),"RING",m,"has no build agent since",time.strftime("%T",time.localtime(gone[m])),"state",r["state"]);sys.exit()
        else:gone.pop(m,None)
    time.sleep(30)
print("end without a ring")

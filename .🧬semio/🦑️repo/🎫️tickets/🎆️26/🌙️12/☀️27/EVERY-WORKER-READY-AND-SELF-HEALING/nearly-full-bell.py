"""🆘 Rings once when one of the named Macs falls below <GiB> free, or when its record has stood still for five minutes, which a full disk can cause; ends then or after <hours>. Reads one small record per Mac every 15 seconds. Usage: nearly-full-bell.py <GiB> <hours> <g1-m02>…"""
import json,sys,time
F,end,M=float(sys.argv[1]),time.time()+float(sys.argv[2])*3600,sys.argv[3:];O="/Users/Shared/semio-store/v1/origins/"
while time.time()<end:
    out=[]
    for m in M:
        try:h=json.load(open(O+m+"/host.json"))
        except(OSError,ValueError):continue
        f,a=h["disk"]["freeBytes"]/2**30,time.time()-h["atMs"]/1000
        if f<F:out.append(f"{m} {f:.2f} GiB free")
        elif a>300:out.append(f"{m} has been silent for {a/60:.0f} minutes, last {f:.2f} GiB")
    if out:print(time.strftime("%T"),"RING",*out,sep=" | ");break
    time.sleep(15)
else:print("time is over")

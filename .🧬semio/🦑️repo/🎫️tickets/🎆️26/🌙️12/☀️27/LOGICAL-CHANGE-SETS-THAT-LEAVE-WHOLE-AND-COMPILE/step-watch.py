"""🔬️ Where a machine's sync spends its round: reads its own activity.json (stage, done, total, sinceMs) four times a second and adds up the time per stage, with the longest stand-still of the progress counter. Reads local files only. Usage: python3 -I step-watch.py <seconds> <m03,m10…>"""
import collections,json,sys,time
M=sys.argv[2].split(",");S={m:collections.Counter() for m in M};last={};trace={m:[] for m in M};end=time.time()+float(sys.argv[1])
while time.time()<end:
    for m in M:
        try:a=json.load(open(f"/Users/Shared/semio-store/v1/origins/g1-{m}/activity.json"))
        except(OSError,ValueError):continue
        k=(a.get("stage"),a.get("done"),a.get("total"));now=time.time()
        if m in last and last[m][0]!=k:trace[m].append((last[m][1],now-last[m][1],last[m][0]));S[m][last[m][0][0]]+=now-last[m][1];last[m]=(k,now)
        elif m not in last:last[m]=(k,now)
    time.sleep(.25)
for m in M:
    print(m,{k:round(v) for k,v in S[m].most_common()},"| last round",{k:round(v/1000) for k,v in (json.load(open(f"/Users/Shared/semio-store/v1/origins/g1-{m}/activity.json"))["stages"]).items() if v>1500})
    [print("   ",time.strftime("%H:%M:%S",time.localtime(t)),f"{d:.0f} s at",k) for t,d,k in sorted(trace[m],key=lambda x:-x[1])[:6]]

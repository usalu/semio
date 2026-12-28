"""Names programs that the memory guard of a machine counts as foreign (`others` in `memory.json` of the store, for the hub its own `warden/state.json`) and that hold more than a third of the memory, at least 8 GB: once when they pass it, again at every doubling. Reads only. Ends at `STOP-LARGE-FOREIGN` in the generated folder."""
import json,os,time
T=os.path.dirname(os.path.abspath(__file__));O="/Users/Shared/semio-store/v1/origins/";H=os.path.expanduser("~/Library/Caches/semio/host-capacity/warden/state.json");said={}
while not os.path.exists(T+"/🗑️generated/STOP-LARGE-FOREIGN"):
    for m,f in [(o,O+o+"/memory.json") for o in sorted(os.listdir(O)) if o.startswith("g1-m")]+[("g1-server",H)]:
        try: j=json.load(open(f))
        except Exception: continue
        if time.time()*1000-j["atMs"]>300000: continue
        for x in j.get("others") or []:
            if x["megabytes"]>max(8000,j["host"]["totalMegabytes"]/3) and x["megabytes"]>=2*said.get((m,x["pid"]),0):
                said[(m,x["pid"])]=x["megabytes"];print(time.strftime("%T"),"LARGE FOREIGN",m,x["megabytes"],"MB of",j["host"]["totalMegabytes"],"pid",x["pid"],x["command"][:160].encode("utf-8","replace").decode(),"| free",j["host"]["availableMegabytes"],"swap",j["host"]["swapUsedMegabytes"],flush=True)
    time.sleep(10)

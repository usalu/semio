import json,sys,time
m=sys.argv[1];n=int(sys.argv[2]);gap=int(sys.argv[3])
for i in range(n):
    d=json.load(open(f"/Users/Shared/semio-store/v1/origins/{m}/attest.json"))
    print(time.strftime("%H:%M:%S"),m,d["code"][:8],"lvl",d.get("publishCode"),"incoming",d["queue"]["incoming"],"files",d["files"],"srv",d["cursors"]["g1-server"]["segment"],"apply",d["latency"]["samples"]["apply"],[ (f["kind"],f["count"]) for f in d["failures"]],flush=True)
    time.sleep(gap)

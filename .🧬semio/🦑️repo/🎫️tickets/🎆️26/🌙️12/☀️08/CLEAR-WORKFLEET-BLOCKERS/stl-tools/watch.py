import json,sys,time,os,glob
S="/Users/Shared/semio-store/v1/origins"
o=sys.argv[1]
a=json.load(open(f"{S}/{o}/attest.json"))
segs=sorted(glob.glob(f"{S}/{o}/segments/*.jsonl"))
last=segs[-1]
print(time.strftime("%H:%M:%S"),o,"srv-cursor",a["cursors"]["g1-server"],"incoming",a["queue"]["incoming"],"files",a["files"],"fail",[(f["kind"],f["count"]) for f in a.get("failures") or []],"pending",a.get("pending"),"ownseg",os.path.basename(last),os.path.getsize(last),"code",a["code"][:8])

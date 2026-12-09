import json,glob,sys,datetime,os
wanted=sys.argv[1:]
rows=[]
for seg in glob.glob("/Volumes/semio-store/v1/origins/*/segments/*.jsonl"):
    for line in open(seg,"rb"):
        if not line.endswith(b"\n"): continue
        e=json.loads(line)
        if any(e.get("path","").endswith(w) for w in wanted): rows.append(e)
def clock(e):
    a,b,c=e["hlc"].split("-",2); return int(a),int(b),c
rows.sort(key=clock)
for e in rows[-30:]:
    print(datetime.datetime.fromtimestamp(clock(e)[0]/1000).strftime("%m-%d %H:%M:%S"),clock(e)[2],e["operation"],str(e.get("sha256")),e.get("path")[-60:])

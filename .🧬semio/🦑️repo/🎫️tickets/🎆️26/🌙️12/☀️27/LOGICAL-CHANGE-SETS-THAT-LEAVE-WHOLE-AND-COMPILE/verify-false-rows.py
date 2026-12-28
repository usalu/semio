"""For every reference row the audit does not report: the true predecessor of the g1-m10 put, looked up in every stored segment of every origin."""
import csv,json,os,time
here=os.path.dirname(os.path.abspath(__file__));store="/Users/Shared/semio-store/v1/origins"
def read(name):
    with open(os.path.join(here,name),encoding="utf8") as handle:return list(csv.DictReader(handle,delimiter="\t",quoting=csv.QUOTE_NONE))
ours={(r["path"],r["overwriting_hlc"]) for r in read("lost-lines-since-1219.tsv")}
missing={r["path"]:r for r in read("overwritten-by-g1-m10-2026-12-27.tsv") if (r["path"],r["m10_hlc"]) not in ours}
found={path:[] for path in missing};needles=[(json.dumps(path,ensure_ascii=False).encode(),path) for path in missing]
for origin in sorted(os.listdir(store)):
    directory=f"{store}/{origin}/segments"
    if not os.path.isdir(directory):continue
    for name in sorted(os.listdir(directory)):
        if name.startswith("._") or not name.endswith(".jsonl"):continue
        path=f"{directory}/{name}"
        with open(path,"rb") as handle:data=handle.read()
        for needle,key in needles:
            if needle not in data:continue
            for line in data.split(b"\n"):
                if needle in line:
                    event=json.loads(line);found[key].append((event["hlc"],origin,event.get("sha256"),event.get("base"),os.path.getmtime(path)))
for path,row in missing.items():
    events=sorted(found[path]);at=next(i for i,e in enumerate(events) if e[0]==row["m10_hlc"]);prior=events[at-1];put=events[at]
    print(path[-60:],"| reference",row["overwritten_origin"],"| true predecessor",prior[1],prior[0],"| put.base==predecessor",put[3]==prior[2],"| put==predecessor",put[2]==prior[2],"| predecessor segment age days",round((time.time()-prior[4])/86400,1))

from pathlib import Path
import json
import sys
import unicodedata

base=Path(sys.argv[1])
selected=sys.argv[2]
head_dir=base/"heads"
origins=base/"origins"
cut=int(sys.argv[3])
heads={}
for path in head_dir.iterdir():
    if path.name.startswith("."):
        continue
    origin,index,extent,lines,clock=path.name.split("_",4)
    if not clock.split("-",1)[0].isdigit():
        continue
    row=(clock,int(index),int(extent))
    if origin not in heads or row>heads[origin]:
        heads[origin]=row
selected=unicodedata.normalize("NFC",selected)
targets={selected,selected.rsplit("/",1)[0]+"/disk-difference.ts",*(unicodedata.normalize("NFC",item) for item in sys.argv[4:])}
needles=[item.rsplit("/",1)[-1].encode() for item in targets]
records=[]
scanned=[]
for origin,(clock,index,extent) in sorted(heads.items()):
    if int(clock.split("-",1)[0])<cut:
        continue
    visible=0
    for segment in sorted((origins/origin/"segments").glob("*.jsonl"),reverse=True):
        if int(segment.stem)>index:
            continue
        with segment.open("rb") as stream:
            first=stream.readline()
            if not first:
                continue
            bound=extent if int(segment.stem)==index else segment.stat().st_size
            stream.seek(0)
            for line in stream:
                if stream.tell()>bound:
                    break
                if any(needle in line for needle in needles):
                    row=json.loads(line)
                    if unicodedata.normalize("NFC",row.get("path","")) in targets:
                        records.append({**row,"segment":segment.name,"publishedHead":clock,"origin":origin})
        visible+=1
        if int(json.loads(first)["hlc"].split("-",1)[0])<cut:
            break
    scanned.append((origin,index,visible))
print(json.dumps({"origins":scanned,"records":sorted(records,key=lambda item:item["hlc"])},ensure_ascii=False))

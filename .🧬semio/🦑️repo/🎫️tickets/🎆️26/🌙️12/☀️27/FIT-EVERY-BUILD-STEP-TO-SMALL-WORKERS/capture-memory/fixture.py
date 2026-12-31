"""🧱️ Writes a scratch checkout with the paths of a persistent snapshot manifest (read only): fixture.py <manifest> <directory>."""
import json,os,sys
manifest,directory=sys.argv[1],sys.argv[2]
live=os.path.join(directory,"live")
entries=json.load(open(manifest,encoding="utf-8"))["entries"]
made=set()
for index,path in enumerate(entries):
    target=os.path.join(live,path)
    parent=os.path.dirname(target)
    if parent not in made:
        os.makedirs(parent,exist_ok=True);made.add(parent)
    name=os.path.basename(path)
    text="{}" if name.endswith(".json") else "[workspace]\n" if path.count("/")==1 and name=="Cargo.toml" else "[package]\nname=\"p%d\"\n"%index if name=="Cargo.toml" else "// %d\n"%index
    with open(target,"w",encoding="utf-8") as file:file.write(text)
segments=os.path.join(directory,"store/v1/origins/g1-test/segments")
os.makedirs(segments,exist_ok=True)
with open(os.path.join(segments,"000000000001.jsonl"),"w") as file:file.write(json.dumps({"version":1,"hlc":"1-000000-g1-test","operation":"put","path":"seed.rs","sha256":"0"*64,"bytes":1,"executable":False})+"\n")
print(len(entries))

"""🔎 Count direct Canvas path eligibility in Draw's authored demo and path fixtures."""
from collections import Counter
from hashlib import sha256
import json
from pathlib import Path
import subprocess

ticket=Path(__file__).parent.resolve()
generated=ticket/"🗑️generated"
out=generated/"dpe"
out.mkdir(exist_ok=True)
root=Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing")
demo=root/"🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🎬️demo/🗣️.dsl.semio"
assert demo.is_file(),demo
entry=out/"t.rs"
entry.write_text(r"""
fn main() {
    let source=std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let document=semio_s_artifact_draw_drawing_model::io::text::snapshot::parse_dsl(&source).unwrap();
    println!("{}",semio_framework_pack_json::to_json_string(&document));
}
""")
flags=(generated/"pc/semio_s_artifact_draw_drawing_scene_mounted.rsp").read_text().splitlines()
keys={"semio_s_artifact_draw_drawing_model","semio_framework_pack_json"}
args=["--edition=2024","-A","warnings","-C","debuginfo=0","-o",str(out/"t"),str(entry)]
found=set()
for flag,value in zip(flags,flags[1:]):
    if flag=="-L":
        args.extend([flag,value])
    if flag=="--extern" and value.split("=",1)[0] in keys:
        args.extend([flag,value])
        found.add(value.split("=",1)[0])
assert found==keys,found
response=out/"t.rsp"
response.write_text("\n".join(args))
subprocess.run(["repo","tools","exec","--light","rustc","--","@"+str(response)],check=True,timeout=140)

def paths(value):
    if isinstance(value,dict):
        items=value.get("segments")
        if isinstance(items,list) and items and all(isinstance(item,dict) and isinstance(item.get("kind"),str) for item in items):
            yield items
        for key,item in value.items():
            if key!="segments":
                yield from paths(item)
    elif isinstance(value,list):
        for item in value:
            yield from paths(item)

def eligible(items):
    def safe(point):
        return isinstance(point,list) and len(point)==2 and all(type(n) in (float,int) and abs(n)<=1_000_000 and int(n)==n for n in point)
    fields={"move":["to"],"line":["to"],"quad":["ctrl","to"],"cubic":["ctrl1","ctrl2","to"],"close":[]}
    return items[0]["kind"]=="move" and all(item["kind"] in fields and all(safe(item.get(key)) for key in fields[item["kind"]]) for item in items)

def record(storage,items):
    key=sha256(json.dumps(items,sort_keys=True,separators=(",",":")).encode()).hexdigest()
    storage[key]=items

def census(storage):
    direct=[items for items in storage.values() if eligible(items)]
    return dict(unique_paths=len(storage), eligible_paths=len(direct), segments=sum(map(len,storage.values())),
                eligible_segments=sum(map(len,direct)), kinds=Counter(item["kind"] for items in storage.values() for item in items))

demo_paths={}
document=json.loads(subprocess.check_output([str(out/"t"),str(demo)],text=True))
for items in paths(document): record(demo_paths,items)
fixtures={}
files=0
for path in sorted(root.rglob("*.json")):
    if path.stat().st_size>8_000_000 or "🧪️tests" not in str(path):
        continue
    try:
        value=json.loads(path.read_text())
    except (PermissionError,UnicodeDecodeError,json.JSONDecodeError):
        continue
    files+=1
    for items in paths(value): record(fixtures,items)
assert demo_paths and fixtures
result={"authoredDemo":census(demo_paths),"fixtureFiles":files,"testFixtures":census(fixtures),
        "demoSha":sha256(demo.read_bytes()).hexdigest()}
print(json.dumps(result,ensure_ascii=False))

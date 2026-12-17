"""🧪 Stage bounded Linux process probes on the coherent sampling candidate."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import json
import sys

ticket=Path(__file__).parent
out=ticket/"🗑️generated"
ancestor=out/"worker-descendant-one-sample-dec13.zip"
parent=sha256(ancestor.read_bytes()).hexdigest()
assert parent=="d47ccfa9091ad69f227a601fccc7af123d3da6748465006d29fefdf09df42f92"
with ZipFile(ancestor) as z:
    manifest=json.loads(z.read("stage.json"))
    sources={path:z.read("tree/"+path).decode() for path in manifest["bases"]}
owner,=(p for p in sources if p.endswith("📡️sampling/🟦️.ts"))
tests,=(p for p in sources if p.endswith("👁️descendants/🟦️.ts"))
policy=str(Path(owner).parent.parent/"🧬️schema/🔣️.json")
sources[policy]=Path(policy).read_text()
manifest["bases"][policy]=sha256(Path(policy).read_bytes()).hexdigest()
peer="--peer-schema" in sys.argv
if peer:
    with ZipFile(out/"worker-linux-bounded-sampling-dec13-peer.zip") as z:
        cut=json.loads(z.read("manifest.json"))
        heads=dict(cut["entries"])
        heads.update((row["path"],row) for row in sorted(cut["matches"],key=lambda row:row["hlc"]))
        exact=heads[policy]["sha256"]
        assert exact=="bb2f692ea8d8cdba115ca0ea33a367f765558bf8d0c2fc9d0dd410891a96e7c1"
        data=z.read("peer/"+exact)
        assert sha256(data).hexdigest()==exact
        sources[policy]=data.decode()
        manifest["bases"][policy]=exact

def replace(path,before,after):
    """🎯 Require one authored contract boundary."""
    assert sources[path].count(before)==1,(path,before)
    sources[path]=sources[path].replace(before,after)

replace(policy,'        "footprintRetryMembers": 32,','        "footprintRetryMembers": 32,\n        "linuxProcessReadConcurrency": 16,')
for language,document in (
    ("The most processes","The maximum concurrent procfs reads in one Linux process table or footprint observation."),
    ("Die meisten Prozesse","Die höchste Zahl gleichzeitig laufender procfs-Lesevorgänge für eine Linux-Prozesstabelle oder Speicherbeobachtung."),
):
    lines=[line for line in sources[policy].splitlines() if '"footprintRetryMembers"' in line and language in line]
    assert len(lines)==1,language
    replace(policy,lines[0],lines[0]+'\n          "linuxProcessReadConcurrency": '+json.dumps(document,ensure_ascii=False)+',')
replace(owner,"/** 🗂️ Reads every live process",'''async function mapLinuxProcessReadsV1<T,R>(items:readonly T[],read:(item:T)=>Promise<R>):Promise<R[]>{
 const result=new Array<R>(items.length),count=Math.min(items.length,LIMITS.linuxProcessReadConcurrency);
 const lane=async(index:number):Promise<void>=>{for(;index<items.length;index+=count)result[index]=await read(items[index]!);};
 await Promise.all(Array.from({length:count},(_,index)=>lane(index)));
 return result;
}

/** 🗂️ Reads every live process''')
replace(owner,'''const rows=await Promise.all((await list()).filter(name=>/^[0-9]+$/u.test(name)).map(async name=>{try{const status=await read("/proc/"+name+"/status");return status===null?undefined:parseProcStatusV1(Number(name),status);}catch{return undefined;}}));''',
'''const rows=await mapLinuxProcessReadsV1((await list()).filter(name=>/^[0-9]+$/u.test(name)),async name=>{try{const status=await read("/proc/"+name+"/status");return status===null?undefined:parseProcStatusV1(Number(name),status);}catch{return undefined;}});''')
replace(owner,'''await Promise.all(pids.map(async pid=>{try{''','''await mapLinuxProcessReadsV1(pids,async pid=>{try{''')
replace(owner,''' }catch{}}));\n return found;''',''' }catch{}});\n return found;''')
replace(owner,'''const kilobytes=await Promise.all(members.map(async member=>{try''','''const kilobytes=await mapLinuxProcessReadsV1(members,async member=>{try''')
replace(owner,'''return resident.get(member)??0;}));''','''return resident.get(member)??0;});''')
sources[tests]+=(ticket/"worker-linux-bounded-sampling-test-dec13.ts").read_text()
manifest.update(id="worker-linux-bounded-sampling-peer-dec13" if peer else "worker-linux-bounded-sampling-dec13",parent={"name":ancestor.name,"sha256":parent},
                outputs={path:sha256(data.encode()).hexdigest() for path,data in sources.items()})
json.loads(sources[policy])
archive=out/(manifest["id"]+".zip")
with ZipFile(archive,"w") as z:
    for name,data in sorted({"stage.json":json.dumps(manifest,ensure_ascii=False,sort_keys=True),
                             **{"tree/"+p:s for p,s in sources.items()}}.items()):
        z.writestr(ZipInfo(name),data.encode(),compress_type=ZIP_DEFLATED)
print(sha256(archive.read_bytes()).hexdigest())

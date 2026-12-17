"""🧪 Guard one coherent descendant-only memory observation."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import json

ticket=Path(__file__).parent
out=ticket/"🗑️generated"
root=Path("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity")
owner=root/"📡️sampling/🟦️.ts"
tests=root/"🧪️tests/👁️descendants/🟦️.ts"
sources={str(path):path.read_text() for path in (owner,tests)}
guards={str(path):sha256(path.read_bytes()).hexdigest() for path in (owner,tests)}

def replace(before,after,count=1):
    """🎯 Require every original boundary to occur the declared number of times."""
    assert sources[str(owner)].count(before)==count,before
    sources[str(owner)]=sources[str(owner)].replace(before,after)

replace("excluded:ReadonlySet<number>;alone?:boolean}>;", "excluded:ReadonlySet<number>;alone?:boolean;omitOwner?:boolean}>;")
replace("""/** 🌲️ Sums the kilobyte column""", """function treeMemoryPidsV1(rows:readonly Readonly<{pid:number;parent:number}>[],root:number,scope?:HostProcessTreeScopeV1):readonly number[]|undefined{
 const members=treePidsV1(rows,root,scope);
 return members.length===0?undefined:scope?.omitOwner===true?members.filter(pid=>pid!==root):members;
}

/** 🌲️ Sums the kilobyte column""")
replace("const members=treePidsV1(rows,root,scope);if(!members.length)return null;",
        "const members=treeMemoryPidsV1(rows,root,scope);if(members===undefined)return null;")
replace("const members=treePidsV1(rows,pid,scope);if(!members.length)return null;",
        "const members=treeMemoryPidsV1(rows,pid,scope);if(members===undefined)return null;if(members.length===0)return 0;",2)
replace("the footprint of its whole tree less the footprint of the process alone, never below zero, and null once the pid is gone",
        "the footprint of its selected children from one sample, and null once the pid is gone")
replace(""" const whole=await observeTreeMegabytesV1(pid,...ports);if(whole===null)return null;
 const alone=[...ports] as unknown[];alone[6]={attached:[],excluded:new Set<number>(),alone:true};
 const own=await observeTreeMegabytesV1(pid,...alone as ObserveTailV1);
 return Math.max(0,whole-(own??0));""", """ const [run,platform,proc,notify,measure,windows,scope,darwin]=ports;
 return observeTreeMegabytesV1(pid,run,platform,proc,notify,measure,windows,
  {attached:[],excluded:new Set<number>(),...scope,omitOwner:true},darwin);""")
sources[str(tests)]+=(ticket/"worker-descendant-one-sample-test-dec13.ts").read_text()
manifest={"id":"worker-descendant-one-sample-dec13","version":1,"bases":guards,
          "outputs":{path:sha256(data.encode()).hexdigest() for path,data in sources.items()}}
archive=out/(manifest["id"]+".zip")
with ZipFile(archive,"w") as z:
    for name,data in sorted({"stage.json":json.dumps(manifest,ensure_ascii=False,sort_keys=True),
                             **{"tree/"+p:s for p,s in sources.items()}}.items()):
        z.writestr(ZipInfo(name),data.encode(),compress_type=ZIP_DEFLATED)
print(sha256(archive.read_bytes()).hexdigest())

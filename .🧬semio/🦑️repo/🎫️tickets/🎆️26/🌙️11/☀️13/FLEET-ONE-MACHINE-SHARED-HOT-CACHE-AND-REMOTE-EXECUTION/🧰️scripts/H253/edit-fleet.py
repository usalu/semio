import sys,json
sys.path.insert(0,"/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H253")
import stage
F="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/"
def sub(path,pairs):
    p=stage.seed(F+path);s=open(p,encoding="utf8").read()
    for a,b in pairs:
        assert s.count(a)==1,(path,a[:70],s.count(a));s=s.replace(a,b)
    open(p,"w",encoding="utf8").write(s)
sub("🟦️.ts",[
('import {fleetWorkerDiskLevelV1,type FleetWorkerDiskV1} from "./💽️worker-disk/🟦️.ts";','import {fleetWorkerDiskLevelV1,type FleetWorkerDiskV1} from "./💽️worker-disk/🟦️.ts";\nimport {CAS_ADMISSION_V1,casStoreMarginV1} from "../🗄️cas/⚖️budget/🟦️.ts";'),
('lastCollection:Readonly<{atMs:number;bytes:number}>|null}>;','lastCollection:Readonly<{atMs:number;bytes:number}>|null;holder?:Readonly<{kind:string;label:string;bytes:number}>}>;'),
('lastCollection:fact.lastCollection===null?null:{atMs:fact.lastCollection.atMs,ageSeconds:Math.max(0,Math.floor((atMs-fact.lastCollection.atMs)/1000)),bytes:fact.lastCollection.bytes}};};','lastCollection:fact.lastCollection===null?null:{atMs:fact.lastCollection.atMs,ageSeconds:Math.max(0,Math.floor((atMs-fact.lastCollection.atMs)/1000)),bytes:fact.lastCollection.bytes},...fact.holder===undefined?{}:{holder:fact.holder}};};'),
('say("image-full","warn",row.id,{id:row.id,percent:Math.floor(row.usedBasisPoints/100)});\n }\n',
'''say("image-full","warn",row.id,{id:row.id,percent:Math.floor(row.usedBasisPoints/100)});
 }
 if(facts.cas?.reserve!==undefined&&facts.cas.lastCollection!==null){
  const cas=facts.cas,margin=casStoreMarginV1({usedBytes:cas.lastCollection!.bytes,capBytes:cas.effectiveCapBytes,freeBytes:cas.reserve!.freeBytes,reserveBytes:cas.reserve!.reserveBytes},CAS_ADMISSION_V1);
  if(margin!=="ok")say(margin==="over"?"cas-over-cap":"cas-near-cap",margin==="over"?"alert":"warn","host-store",{used:gib(cas.lastCollection!.bytes),cap:gib(cas.effectiveCapBytes),free:gib(cas.reserve!.freeBytes),reserve:gib(cas.reserve!.reserveBytes),holder:cas.holder===undefined?"?":`${cas.holder.kind} ${cas.holder.label}`,holderSize:cas.holder===undefined?"?":gib(cas.holder.bytes)});
 }
'''),
])
p=stage.seed(F+"🧬️schema/🔣️.json");s=open(p,encoding="utf8").read()
holder='"holder": {"type": "object", "additionalProperties": false, "required": ["kind", "label", "bytes"], "properties": {"kind": {"type": "string"}, "label": {"type": "string"}, "bytes": {"type": "integer", "minimum": 0}}}'
d=json.loads(s)
for name in("CasFact","CasSection"):
    props=d["definitions"][name]["properties"]
    assert "holder" not in props
# textual insertion keeps formatting of the document: find the definitions' lastCollection property end
import re
def insert(name):
    global s
    i=s.index('"%s": {'%name)
    j=s.index('"lastCollection":',i)
    k=s.index("}\n",s.index("\n",j)) if False else None
    return i,j
for name in("CasFact","CasSection"):
    i=s.index('\n    "%s": {'%name)
    j=s.index('"lastCollection"',i)
    print(name,repr(s[j-40:j+20]))
open("/dev/stdout","w").write("")

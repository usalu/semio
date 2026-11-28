import sys,os,re
sys.path.insert(0,os.path.dirname(__file__))
from lib import *
SP2="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H144/stage-2/tree/"
D=LIB+"🏗️build/🩺️doctor/🧪️tests/"
rel=D+"🔎️probes/🟦️.ts"
src=open(SP2+rel,encoding="utf8").read()
lines=src.split("\n")
def find(prefix):
    for i,l in enumerate(lines):
        if l.startswith(prefix): return i
    raise Exception(prefix)
i_grow=find('test.skipIf(process.platform!=="darwin"||statfsSync')
j=i_grow
while not lines[j].startswith("},120000);"): j+=1
grow="\n".join(lines[i_grow:j+1])
rest=lines[:i_grow]+lines[j+2:]   # drop blank after
def grab(prefix):
    i=find(prefix); return lines[i]
def grab_block(prefix,end_prefix):
    i=find(prefix);k=i
    while not lines[k].startswith(end_prefix): k+=1
    return lines[i:k+1]
helpers=[]
fresh_l=grab("const fresh=")
helpers+= [grab("const fresh="),grab("const ports="),grab("const context="),grab("const write="),grab("const partitionDirectory="),grab("const read=")]
helpers+= [grab("const imageTool=")]+grab_block("const imageRow=","};")+[grab("const attachImage="),grab("const releaseImage=")]
exports=[]
for h in helpers: exports.append(re.sub(r"^const ","export const ",h))
support='''import {expect} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import budget from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json" with {type:"json"};
import {DOCTOR_POLICY_V1} from "../../🟦️.ts";
import {doctorPortsV1,type DoctorPortsV1} from "../../🔌️ports/🟦️.ts";
import type {DoctorProbeContextV1,DoctorProbeV1} from "../../🔎️probes/📋️contract/🟦️.ts";

/** 🧰️ The fixtures the doctor probe tests share: temporary roots (`releaseDoctorFixturesV1` removes them), the doctor ports and probe context over a root, file writing with an age, the partition directory of the storage budget and the image tools of macOS. */
const roots:string[]=[];
export const releaseDoctorFixturesV1=():void=>{for(const root of roots.splice(0))rmSync(root,{recursive:true,force:true});};
'''
support+="\n".join(exports)+"\n"
support=support.replace('export const fresh=():string=>{const root=mkdtempSync(join(tmpdir(),"dr-"));roots.push(root);return root;};','export const fresh=():string=>{const root=mkdtempSync(join(tmpdir(),"dr-"));roots.push(root);return root;};')
os.makedirs(os.path.dirname(stage_path("stage-2",D+"🧰️support/🟦️.ts")),exist_ok=True)
open(stage_path("stage-2",D+"🧰️support/🟦️.ts"),"w",encoding="utf8").write(support)
# probes: remove helper definitions, import from support
out=[]
drop=set()
for h in helpers:
    drop.add(h)
skip=0
i=0
while i<len(rest):
    l=rest[i]
    if l in drop: i+=1;continue
    if l.startswith("const imageRow="):
        while not rest[i].startswith("};"): i+=1
        i+=1;continue
    out.append(l);i+=1
txt="\n".join(out)
txt=txt.replace('const roots:string[]=[],children:{kill:()=>void}[]=[];','const children:{kill:()=>void}[]=[];')
txt=txt.replace('afterAll(()=>{for(const child of children)try{child.kill();}catch{}for(const root of roots)rmSync(root,{recursive:true,force:true});});','afterAll(()=>{for(const child of children)try{child.kill();}catch{}releaseDoctorFixturesV1();});')
txt=txt.replace('import {typecheckProbeV1} from "../../🔎️probes/🔬️typecheck/🟦️.ts";','import {typecheckProbeV1} from "../../🔎️probes/🔬️typecheck/🟦️.ts";\nimport {attachImage,context,fresh,imageRow,imageTool,partitionDirectory,ports,read,releaseDoctorFixturesV1,releaseImage,write} from "../🧰️support/🟦️.ts";')
os.makedirs(os.path.dirname(stage_path("stage-2",rel)),exist_ok=True)
open(stage_path("stage-2",rel),"w",encoding="utf8").write(txt)
newtest='''import {afterAll,expect,test} from "bun:test";
import {lstatSync,mkdirSync,readFileSync,realpathSync,statfsSync} from "node:fs";
import {join} from "node:path";
import budget from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json" with {type:"json"};
import type {DoctorFactsV1} from "../../🟦️.ts";
import {DOCTOR_REPAIRS_V1} from "../../🔎️probes/🟦️.ts";
import {storageProbeV1} from "../../🔎️probes/💾️storage/🟦️.ts";
import {acquireResourceLease,requireMaterializedPathV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {attachImage,context,fresh,imageRow,partitionDirectory,ports,read,releaseDoctorFixturesV1,releaseImage,imageTool,write} from "../🧰️support/🟦️.ts";

afterAll(releaseDoctorFixturesV1);

'''
g=grow.replace('test.skipIf(process.platform!=="darwin"||statfsSync(tmpdir()).bavail*statfsSync(tmpdir()).bsize<budget.partitions.dependencies.needBytes.darwin+10*1073741824)(','test(')
open(stage_path("stage-2",D+"💽️storage-grow-image/🟦️.ts"),"w",encoding="utf8").write(newtest+g+"\n") if os.makedirs(os.path.dirname(stage_path("stage-2",D+"💽️storage-grow-image/🟦️.ts")),exist_ok=True) is None else None
print(len(helpers),i_grow,j)

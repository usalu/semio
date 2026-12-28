"""🕳️ Builds fleet-absent-stage: a checkout named in SEMIO_FLEET_ABSENT has no fleet facts, machine file or keys; the test preload names its own, and the two leaks tests use a root of their own. The new files lie in the stage tree already. Usage: python3 -I fleet-absent-stage.py"""
import hashlib,json,os
R='/Users/ueli/Documents/semio/';H=os.path.expanduser('~/.local/share/semio/');S=H+'fleet-absent-stage/'
G=H+'test-state-guard-stage/';AHEAD=json.load(open(G+'stage.json'))['bases']
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/';F=L+'🏗️build/🌐️remote-cache/🛰️fleet/';bases={};edits={}
def one(path,a,b,count=1):
    source=(G+'tree/' if path in AHEAD else R)+path
    t=edits[path] if path in edits else open(source,encoding='utf8').read()
    if path not in edits:
        data=t.encode();h=hashlib.sha256(data).hexdigest();bases[path]=h;os.makedirs(S+'base',exist_ok=True);open(S+'base/'+h,'wb').write(data)
    assert t.count(a)==count,(path,a,t.count(a));edits[path]=t.replace(a,b)

p=F+'🧬️schema/🔣️.json'
one(p,'"definitions": {\n','''"definitions": {
    "Absence": {"description": "A checkout root named in the variable (a JSON list of absolute roots) has no fleet facts, no machine file and no keys for the process and its children: a program answers as on a machine without a fleet, never waits, asks nobody and writes nothing to the group store. It only takes away: it opens no path and names no other root; a value that is no such list takes every root away. The test preload names the checkout it runs in and the live root. A test that needs the real fleet says so here by name and reason: there is none.", "const": {"environment": "SEMIO_FLEET_ABSENT", "testEnvironment": "SEMIO_TEST_ARTIFACT_DIR", "said": {"en": "SEMIO_FLEET_ABSENT is set: the fleet of the named checkouts counts as absent", "de": "SEMIO_FLEET_ABSENT ist gesetzt: die Flotte der genannten Checkouts gilt als nicht vorhanden"}}},
''')

p=F+'🟦️.ts'
one(p,'import {STORE_REACH_POLICY_V1,storeReachableV1} from "../🛜️store-reach/🟦️.ts";\n','import {STORE_REACH_POLICY_V1,storeReachableV1} from "../🛜️store-reach/🟦️.ts";\nimport {fleetAbsentV1} from "./🕳️absence/🟦️.ts";\n')
one(p,' try{const value=(JSON.parse(readFileSync(machinePathV1(root,".cache","f","machine.json"),"utf8")) as {storeRoot?:unknown}).storeRoot;',' const file=machinePathV1(root,".cache","f","machine.json");\n if(fleetAbsentV1(file))return undefined;\n try{const value=(JSON.parse(readFileSync(file,"utf8")) as {storeRoot?:unknown}).storeRoot;')
one(p,' try{\n  const value=JSON.parse(readFileSync(fleetCacheLocalPathV1(root),"utf8")) as FleetCacheLocalCopyV1;',' const file=fleetCacheLocalPathV1(root);\n if(fleetAbsentV1(file))return undefined;\n try{\n  const value=JSON.parse(readFileSync(file,"utf8")) as FleetCacheLocalCopyV1;')
one(p,' try{const value=(JSON.parse(readFileSync(machinePathV1(root,".cache","f","machine.json"),"utf8")) as {groupId?:unknown}).groupId;',' const file=machinePathV1(root,".cache","f","machine.json");\n if(fleetAbsentV1(file))return undefined;\n try{const value=(JSON.parse(readFileSync(file,"utf8")) as {groupId?:unknown}).groupId;')
one(p,'export function refreshFleetCacheFactsV1(options:FleetCacheRefreshOptionsV1):Promise<FleetCacheRefreshV1>{\n','export function refreshFleetCacheFactsV1(options:FleetCacheRefreshOptionsV1):Promise<FleetCacheRefreshV1>{\n if(fleetAbsentV1(fleetCacheLocalPathV1(options.root)))return Promise.resolve({state:"absent",copy:undefined});\n')

p=F+'🪪️identity/🟦️.ts'
one(p,'import{machinePathV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";\n','import{machinePathV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";\nimport {fleetAbsentV1} from "../🕳️absence/🟦️.ts";\n')
one(p,' try{\n  const value=JSON.parse(readFileSync(machinePathV1(root,".cache","f","machine.json"),"utf8")) as {originId?:unknown;groupId?:unknown;storeRoot?:unknown};',' const file=machinePathV1(root,".cache","f","machine.json");\n if(fleetAbsentV1(file))return undefined;\n try{\n  const value=JSON.parse(readFileSync(file,"utf8")) as {originId?:unknown;groupId?:unknown;storeRoot?:unknown};')
one(p,' const path=keyPath(root,role);\n try{\n  const stamp=',' const path=keyPath(root,role);\n if(fleetAbsentV1(path))return undefined;\n try{\n  const stamp=')
one(p,'export function signFleetDocumentV1(root:string,role:FleetRoleV1,label:string,text:string):Readonly<{origin:string;signature:string}>|undefined{\n','export function signFleetDocumentV1(root:string,role:FleetRoleV1,label:string,text:string):Readonly<{origin:string;signature:string}>|undefined{\n if(fleetAbsentV1(keyPath(root,role)))return undefined;\n')
one(p,' const admin=options.originId===`${options.group}-server`,keys:Partial<Record<FleetRoleV1,string>>={},fresh=new Map<string,KeyObject>();\n',' if(fleetAbsentV1(registrationPath(options.root)))throw Error("Fleet identity of an absent fleet is never made or renewed");\n const admin=options.originId===`${options.group}-server`,keys:Partial<Record<FleetRoleV1,string>>={},fresh=new Map<string,KeyObject>();\n')

p=F+'📣️publication/🟦️.ts'
one(p,'import{machinePathV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";\n','import{machinePathV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";\nimport {fleetAbsentV1} from "../🕳️absence/🟦️.ts";\n')
one(p,'  const id=(JSON.parse(await readFile(machinePathV1(root,".cache","f","machine.json"),"utf8")) as {groupId?:string}).groupId,','  const file=machinePathV1(root,".cache","f","machine.json");\n  if(fleetAbsentV1(file))return undefined;\n  const id=(JSON.parse(await readFile(file,"utf8")) as {groupId?:string}).groupId,')

p=L+'⚡️caching/💾️storage/🔒️enforcement/📦️budget/🚧️fence/📜️script.ts'
one(p,'import {guardLiveStateV1} from "./🟨️.mjs";\n','import {guardLiveStateV1} from "./🟨️.mjs";\nimport {declareFleetAbsentV1} from "../../../../../🏗️build/🌐️remote-cache/🛰️fleet/🕳️absence/🟦️.ts";\n')
one(p,'guardLiveStateV1(checkout===null?[]:[checkout]);','declareFleetAbsentV1([checkout,process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT].flatMap(root=>root?[root]:[]));\nguardLiveStateV1(checkout===null?[]:[checkout]);')

p=L+'⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🕵️leaks/🟦️.ts'
one(p,'import {startRemoteCacheServerV1}','import {setAsideMachineStateV1} from "../../../../💾️storage/🔒️enforcement/📦️budget/🚧️fence/🟦️.ts";\nimport {startRemoteCacheServerV1}')
one(p,'process.env.SEMIO_CAS_ROOT=join(root,"cas");offload.writeUnitCostV1(','process.env.SEMIO_CAS_ROOT=join(root,"cas");const restore=setAsideMachineStateV1();offload.writeUnitCostV1(')
one(p,'SEMIO_OFFLOAD:"finals",SEMIO_REMOTE_EXECUTION_SCHEDULER:"",','SEMIO_OFFLOAD:"finals",SEMIO_WORKSPACE_ROOT:cwd,SEMIO_REMOTE_EXECUTION_SCHEDULER:"",')
one(p,'SEMIO_BUILD_PASS_PLACEMENT:"fleet-only",SEMIO_REMOTE_EXECUTION_SCHEDULER:"",','SEMIO_BUILD_PASS_PLACEMENT:"fleet-only",SEMIO_WORKSPACE_ROOT:cwd,SEMIO_REMOTE_EXECUTION_SCHEDULER:"",')
one(p,'let diagnostic="";const write=process.stderr.write;\n try{process.stderr.write=((chunk:unknown)=>{diagnostic+=String(chunk);return true;}) as typeof process.stderr.write;const result=await compile(cwd,cache,"first","offered"','let diagnostic="";const write=process.stderr.write,restore=setAsideMachineStateV1();\n try{process.stderr.write=((chunk:unknown)=>{diagnostic+=String(chunk);return true;}) as typeof process.stderr.write;const result=await compile(cwd,cache,"first","offered"')

# the two repaired tests put their variables back where they restore the content store
t=edits[p];lines=t.split('\n');done=0
for name in ('final-only expensive component reports the worker-fit gate','final-only offered unit reports the exact fallback reason'):
    at=next(i for i,l in enumerate(lines) if name in l)
    end=next(i for i in range(at+1,len(lines)) if lines[i].startswith('}'))
    block='\n'.join(lines[at:end+1]);assert block.count('process.stderr.write=write;')==1,name
    lines[at:end+1]=block.replace('process.stderr.write=write;','process.stderr.write=write;restore();').split('\n');done+=1
assert done==2;edits[p]='\n'.join(lines)

for path,t in edits.items():
    os.makedirs(os.path.dirname(S+'tree/'+path),exist_ok=True);open(S+'tree/'+path,'w',encoding='utf8').write(t)
for a,_,files in os.walk(S+'tree'):
    for f in files:
        path=os.path.relpath(os.path.join(a,f),S+'tree')
        if path not in bases: assert not os.path.exists(R+path),path;bases[path]=None
json.dump({"version":1,"id":"fleet-absent-stage","lane":"agent","title":"A test process has no fleet: the named checkouts have no facts, machine file or keys","after":["foreign-root-stage","test-state-guard-stage"],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(bases),'files')

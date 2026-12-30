"""🤐️ Builds `silent-machines-get-no-tests-stage`: a machine whose replica publishes nothing holds unsaved work of its people and gets no test, type check or cargo gate of others. Sits on `bounce-names-the-machine-stage`. Usage: python3 -I silent-machines-stage.py"""
import hashlib,json,os,shutil
R='/Users/ueli/Documents/semio/';H='/Users/ueli/.local/share/semio/';S=H+'silent-machines-get-no-tests-stage/';LAYERS=[R];C='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/'
shutil.rmtree('/Users/ueli/.local/share/semio/silent-machines-get-no-tests-stage',ignore_errors=True);os.makedirs(S+'base');bases={}
def put(p,t):os.makedirs(os.path.dirname(S+'tree/'+p),exist_ok=True);open(S+'tree/'+p,'w',encoding='utf8').write(t)
def edit(p,*pairs):
    b=open(next(r for r in LAYERS if os.path.exists(r+p))+p,'rb').read();h=hashlib.sha256(b).hexdigest();bases[p]=h;open(S+'base/'+h,'wb').write(b);t=b.decode()
    for a,c in pairs:assert t.count(a)==1,(p[-50:],t.count(a),a[:90]);t=t.replace(a,c)
    put(p,t)
def new(p,t):bases[p]=None;put(p,t)
new(C+'🤐️silent/🟦️.ts','''/** 🤐️ Machines whose replica publishes nothing (`publishGround` of their own attestation): what their people changed exists only there, and a crash under the memory of foreign jobs could lose it or send it over newer texts. They get no work of others.
 * @see ../../../../../../🤝️shared-worktree/🩺️attest/🟦️.ts `FleetAttestationV1` */
import {readFileSync,readdirSync} from "node:fs";
import {join} from "node:path";

/** 📏️ How old an attestation may be and still say something, and how many machines one request may name (the scheduler takes 16 and the ones that failed the file need room). */
export const SILENT_POLICY_V1=Object.freeze({freshMilliseconds:86_400_000,maximum:12});

/** ⚖️ Whether an attestation says that its machine publishes nothing. Pure. */
export function attestedSilentV1(value:unknown,nowMs:number,policy=SILENT_POLICY_V1):boolean{
 if(typeof value!=="object"||value===null)return false;
 const {publishGround:ground,wallMs}=value as {publishGround?:unknown;wallMs?:unknown};
 return typeof ground==="string"&&ground!=="ok"&&typeof wallMs==="number"&&nowMs-wallMs<=policy.freshMilliseconds;
}

/** 🔭️ The silent machines of the fleet store at `storeRoot`, sorted; none without a store. A machine whose attestation cannot be read is not judged here: its readiness record decides. */
export function silentOriginsV1(storeRoot:string|undefined,nowMs:number=Date.now(),policy=SILENT_POLICY_V1):readonly string[]{
 if(storeRoot===undefined)return [];
 const origins=join(storeRoot,"v1","origins");let names:string[];
 try{names=readdirSync(origins);}catch{return [];}
 return Object.freeze(names.filter(name=>{try{return attestedSilentV1(JSON.parse(readFileSync(join(origins,name,"attest.json"),"utf8")),nowMs,policy);}catch{return false;}}).sort().slice(0,policy.maximum));
}
''')
edit(C+'🔌️client/🟦️.ts',
 ('import {fleetHeadersV1} from "../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";\n','import {fleetHeadersV1,readFleetMachineV1} from "../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";\nimport {silentOriginsV1} from "../🤐️silent/🟦️.ts";\n'),
 ('  const eligiblePeers=async()=>{\n   const ready=await replica.peers?.(input.target?.platform,cancelled,worker);\n','  const silent=worker===undefined?silentOriginsV1(readFleetMachineV1(input.root)?.storeRoot):[];\n  const eligiblePeers=async()=>{\n   const ready=(await replica.peers?.(input.target?.platform,cancelled,worker))?.filter(origin=>!silent.includes(origin));\n'),
 ('const avoided=new Set(input.avoid??[]),','const avoided=new Set([...input.avoid??[],...silent]),'),
 ('the worker checks its replic','the worker checks its replic') if False else ('/** 🚀️ Hands one test file to an idle Ready machine of the fleet and waits for it: takes the Ready machines of this platform from their readiness records (`peers`),','/** 🚀️ Hands one test file to an idle Ready machine of the fleet and waits for it: takes the Ready machines of this platform from their readiness records (`peers`), without the ones that publish nothing (`🤐️silent`, unless `target` names one),'))
T=C+'🧪️tests/🤐️silent/'
NOW=1_800_000_000_000
new(T+'🔣️.json',json.dumps({"nowMs":NOW,"machines":[
 {"origin":"g1-m01","attest":{"publishGround":"unsealed","wallMs":NOW-30000},"silent":True},
 {"origin":"g1-m02","attest":{"publishGround":"ok","wallMs":NOW-30000},"silent":False},
 {"origin":"g1-m03","attest":{"publishGround":"sync-off","wallMs":NOW-86400000},"silent":True},
 {"origin":"g1-m04","attest":{"publishGround":"unsealed","wallMs":NOW-86400001},"silent":False},
 {"origin":"g1-m05","attest":{"wallMs":NOW},"silent":False},
 {"origin":"g1-m06","attest":{"publishGround":"unsealed"},"silent":False},
 {"origin":"g1-m07","attest":[],"silent":False}]},ensure_ascii=False,indent=1)+'\n')
new(T+'🐍️.py','''#!/usr/bin/env python3
"""🐍️ Independent oracle: which attestations of a store folder say that their machine publishes nothing."""
import datetime
import json
import pathlib
import sys

root, now = pathlib.Path(sys.argv[1]), datetime.datetime.fromtimestamp(int(sys.argv[2]) / 1000, datetime.timezone.utc)
silent = []
for path in sorted(root.glob("v1/origins/*/attest.json")):
    try:
        value = json.loads(path.read_text("utf-8"))
        written = datetime.datetime.fromtimestamp(value["wallMs"] / 1000, datetime.timezone.utc)
        if value["publishGround"] != "ok" and now - written <= datetime.timedelta(days=1):
            silent.append(path.parent.name)
    except (ValueError, KeyError, TypeError):
        pass
print(json.dumps(silent))
''')
new(T+'🟦️.ts','''/** 🤐️ Law: a machine that publishes nothing gets no job of others, whatever its readiness record says, neither pinned nor through the scheduler; a request that names it still reaches it.
 * @see ../../🤐️silent/🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {offloadCheckoutTestV1} from "../../🔌️client/🟦️.ts";
import {OFFLOAD_POLICY_V1,type OffloadSessionV1} from "../../../🟦️.ts";
import {attestedSilentV1,SILENT_POLICY_V1,silentOriginsV1} from "../../🤐️silent/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const scratch=(run:(directory:string)=>Promise<void>|void)=>async()=>{const directory=realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"checkout-silent-")));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const store=(root:string,rows:readonly Readonly<{origin:string;attest:unknown}>[]):string=>{for(const row of rows){mkdirSync(join(root,"store/v1/origins",row.origin),{recursive:true});writeFileSync(join(root,"store/v1/origins",row.origin,"attest.json"),JSON.stringify(row.attest));}return join(root,"store");};

test("the machines of a store that publish nothing, as the Python oracle finds them",scratch(root=>{
 const at=store(root,fixture.machines),want=fixture.machines.filter(row=>row.silent).map(row=>row.origin);
 mkdirSync(join(at,"v1/origins/g1-m08"),{recursive:true});writeFileSync(join(at,"v1/origins/g1-m08/attest.json"),"{torn");
 expect(silentOriginsV1(at,fixture.nowMs)).toEqual(want);for(const row of fixture.machines)expect(attestedSilentV1(row.attest,fixture.nowMs),row.origin).toBe(row.silent);
 const oracle=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py"),at,String(fixture.nowMs)],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);expect(JSON.parse(oracle.stdout)).toEqual(want);
 expect(silentOriginsV1(undefined)).toEqual([]);expect(silentOriginsV1(join(root,"none"))).toEqual([]);
}));

test("one request never names more silent machines than leave room for the ones that fail it",scratch(root=>{
 const many=Array.from({length:20},(_,index)=>({origin:"g1-m"+String(index+10),attest:{publishGround:"unsealed",wallMs:fixture.nowMs}}));
 expect(silentOriginsV1(store(root,many),fixture.nowMs)).toHaveLength(SILENT_POLICY_V1.maximum);expect(SILENT_POLICY_V1.maximum).toBeLessThan(16);
}));

const session:OffloadSessionV1={endpoint:"http://x",content:{} as never,instance:"main",token:undefined,executionToken:undefined,workspace:undefined};
const ask=async(root:string,peers:readonly string[],worker?:string)=>{
 const asked:{pin?:string;avoid?:string}[]=[],shipped:unknown[]=[];
 mkdirSync(join(root,".cache/f"),{recursive:true});writeFileSync(join(root,".cache/f/machine.json"),JSON.stringify({version:1,originId:"g1-server",groupId:"g1",storeRoot:join(root,"store")}));
 const ship=(async(input:{platform?:readonly {name:string;value:string}[]})=>{shipped.push(input);const property=(name:string)=>input.platform?.find(row=>row.name===name)?.value;asked.push({pin:property(OFFLOAD_POLICY_V1.property.pin),avoid:property(OFFLOAD_POLICY_V1.property.avoid)});return {digest:{hash:"b".repeat(64),size:1},release:async()=>undefined,repair:async()=>undefined};}) as never;
 const outcome=await offloadCheckoutTestV1({root,memoRoot:root,environment:{},file:"lib/a.test.ts",budgetSeconds:10,language:"en",retryMilliseconds:0,...worker===undefined?{}:{target:{platform:undefined as never,worker}},ports:{replica:{origin:"g1-server",cut:async()=>({"g1-server":{segment:1,bytes:1}}),ready:async()=>({ready:true,detail:""}),digest:()=>"a".repeat(64),peers:async()=>peers} as never,openSession:async()=>session,ship,execute:(async()=>({kind:"declined",reason:"no-idle-machine",detail:""})) as never}});
 return {outcome,asked,shipped};
};

test("a silent machine that calls itself ready is neither pinned nor left to the scheduler, and a fleet of silent machines only is no fleet",scratch(async root=>{
 const wallMs=Date.now();store(root,[{origin:"g1-m03",attest:{publishGround:"unsealed",wallMs}},{origin:"g1-m16",attest:{publishGround:"ok",wallMs}}]);
 const mixed=await ask(root,["g1-m03","g1-m16"]);
 expect(mixed.asked.length,JSON.stringify(mixed.outcome)).toBeGreaterThan(0);
 for(const row of mixed.asked){expect(row.avoid).toBe("g1-m03");expect(row.pin).not.toBe("g1-m03");}
 const alone=await ask(root,["g1-m03"]);
 expect(alone.asked).toEqual([]);expect(alone.outcome).toMatchObject({kind:"local",reason:"no-idle-machine"});
}));
''')
json.dump({"version":1,"id":"silent-machines-get-no-tests-stage","lane":"agent","title":"A machine that publishes nothing gets no work of others","after":[],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(bases),'files')

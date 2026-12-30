/** 🤐️ Law: a machine that publishes nothing gets no job of others, whatever its readiness record says, neither pinned nor through the scheduler; a request that names it still reaches it.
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

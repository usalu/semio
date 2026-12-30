/** 🛬️ Contract: a clean-up counts the bytes it was called for. The held and the arriving bytes count towards the mark together, the pass aims at the low mark, and the usage figure and the census written afterwards hold only what the store holds. */
import {afterAll,describe,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,statSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {cacheMaintenanceCollectSpecV1,runCacheMaintenanceV1} from "../../../../🌐️remote-execution/🛰️sidecar/🗄️cache/🧒️maintenance/🟦️.ts";
import maintenance from "../../../../🌐️remote-execution/🛰️sidecar/🗄️cache/🧒️maintenance/🧬️schema/🔣️.json" with {type:"json"};
import {casSliceNeedBytesV1} from "../../../✂️slice/🟦️.ts";
import {collectCasV1,readCasCensusV1,readCasUsageHintV1} from "../../../🧹️collector/🟦️.ts";
import {CAS_POLICY_V1} from "../../../🧬️schema/🟦️.ts";
import {createCasGuardV1,resetCasGuardsV1,type CasHostCollectionRequestV1} from "../../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const scratch:string[]=[],python=testPythonV1(),{store,partition:disk}=vectors;
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

const policy={...CAS_POLICY_V1,capBytes:store.capBytes,minimumCapBytes:1,minAgeMs:0,areas:[],sliceShards:256,sliceConcurrency:1};
const roomy={partition:"/v",totalBytes:2**40,freeBytes:2**39,role:"cache-host" as const};

function filled(objects:number,bytes:number):string{
 resetCasGuardsV1();
 const root=mkdtempSync(join(tmpdir(),"guard-arriving-"));scratch.push(root);mkdirSync(join(root,"v1"),{recursive:true});
 const old=Date.now()/1000-86400;
 for(let index=0;index<objects;index++){const digest=createHash("sha256").update(`object ${index}`).digest("hex"),path=join(root,"v1","o",digest.slice(0,2),digest.slice(2));mkdirSync(dirname(path),{recursive:true});writeFileSync(path,new Uint8Array(bytes).fill(1));utimesSync(path,old+index,old+index);}
 writeFileSync(join(root,"v1","usage.json"),JSON.stringify({version:1,bytes:objects*bytes,contentBytes:objects*bytes,atMs:Date.now()-2000,measuredBytes:objects*bytes,measuredContentBytes:objects*bytes,measuredAtMs:Date.now()-1000}));
 return root;
}
const heldOnDisk=(root:string):number=>readdirSync(join(root,"v1","o")).flatMap(shard=>readdirSync(join(root,"v1","o",shard)).map(name=>statSync(join(root,"v1","o",shard,name)).size)).reduce((sum,size)=>sum+size,0);

describe("how much a clean-up frees",()=>{
 test.each(vectors.cases.map(row=>[row.name,row] as const))("%s",(_name,row)=>{
  const {running,floorBytes}=row as {running?:boolean;floorBytes?:number};
  expect(casSliceNeedBytesV1({usedBytes:row.heldBytes,incomingBytes:row.arrivingBytes,capBytes:row.capBytes,lowWatermark:vectors.lowWatermark,highWatermark:vectors.highWatermark,partitionNeedBytes:0,...running===undefined?{}:{running},...floorBytes===undefined?{}:{floorBytes}})).toBe(row.collectBytes);
 });
 test.skipIf(!python)("an independent Python model finds the same amounts",()=>{
  const answer=Bun.spawnSync([python!,"-I",join(import.meta.dir,"🐍️.py")],{stdin:new TextEncoder().encode(JSON.stringify(vectors)),stdout:"pipe",stderr:"pipe"});
  expect(answer.stderr.toString()).toBe("");
  expect(JSON.parse(answer.stdout.toString())).toEqual({cases:vectors.cases.map(row=>row.collectBytes),store:store.cases.map(row=>row.evicted),partition:disk.cases.map(row=>row.evicted)});
 });
});

describe("one walk of a real store",()=>{
 test.each(store.cases.map(row=>[row.name,row] as const))("%s",async(_name,row)=>{
  const root=filled(row.objects,store.objectBytes),result=await collectCasV1({root,policy,areas:[],incomingBytes:row.arrivingBytes}),left=(row.objects-row.evicted)*store.objectBytes;
  expect({evicted:result.evicted,freedBytes:result.freedBytes,held:heldOnDisk(root)}).toEqual({evicted:row.evicted,freedBytes:row.evicted*store.objectBytes,held:left});
  expect((await readCasUsageHintV1(root))?.bytes).toBe(left);
  const census=await readCasCensusV1(root);expect({objects:census?.objects,bytes:census?.bytes}).toEqual({objects:row.objects-row.evicted,bytes:left});
 });
 test.each(disk.cases.map(row=>[row.name,row] as const))("%s",async(_name,row)=>{
  const root=filled(disk.objects,disk.objectBytes),partition={partition:"/v",totalBytes:disk.totalBytes,freeBytes:disk.totalBytes-disk.usedBytes};
  const result=await collectCasV1({root,policy:{...policy,capBytes:2**30,partition:{...policy.partition,highUsedFraction:disk.highUsedFraction,lowUsedFraction:disk.lowUsedFraction}},areas:[],partition,incomingBytes:row.arrivingBytes});
  expect(result.evicted).toBe(row.evicted);
  expect((await readCasUsageHintV1(root))?.bytes).toBe((disk.objects-row.evicted)*disk.objectBytes);
 });
});

describe("the guard of the cache host",()=>{
 test.each(store.cases.map(row=>[row.name,row] as const))("%s",async(_name,row)=>{
  const root=filled(row.objects,store.objectBytes),guard=createCasGuardV1({root,policy,partition:()=>roomy}),left=(row.objects-row.evicted)*store.objectBytes;
  await guard.admit(row.arrivingBytes);await guard.settle();
  expect(heldOnDisk(root)).toBe(left);
  expect((await readCasUsageHintV1(root))?.bytes).toBe(left);
  if(row.evicted>0)expect(JSON.parse(readFileSync(join(root,"v1","slice.json"),"utf8")).estimateBytes).toBe(left);
 });
 test("the request to the maintenance child carries what arrives, and its schema declares it",async()=>{
  const row=store.cases[0]!,root=filled(row.objects,store.objectBytes),asked:CasHostCollectionRequestV1[]=[];
  const guard=createCasGuardV1({root,policy,partition:()=>roomy,offload:async request=>{asked.push(request);return{status:"idle",partial:false,dryRun:false,scanned:0,evicted:0,freedBytes:0,busy:0,skipped:0,totals:{} as never,byReason:{} as never};}});
  await guard.admit(row.arrivingBytes);await guard.settle();
  expect(asked.map(request=>request.incomingBytes)).toEqual([row.arrivingBytes]);
  const spec=cacheMaintenanceCollectSpecV1(asked[0]!,1);
  expect(spec).toMatchObject({job:"collect-store",incomingBytes:row.arrivingBytes,nowMs:1});
  for(const key of Object.keys(spec))expect(Object.keys(maintenance.definitions.Spec.properties)).toContain(key);
 });
 test("the real child frees for what arrives",async()=>{
  const row=store.cases[0]!,root=filled(row.objects,store.objectBytes);
  const answer=await runCacheMaintenanceV1(cacheMaintenanceCollectSpecV1({root,home:root,policy,partition:roomy,automatic:true,incomingBytes:row.arrivingBytes},Date.now()),{entry:join(import.meta.dir,"..","..","..","..","🌐️remote-execution","🛰️sidecar","🗄️cache","🧒️maintenance","🧿️entry","🟦️.ts"),environment:{}}) as {collection:{freedBytes:number}};
  expect(answer.collection.freedBytes).toBe(row.evicted*store.objectBytes);
 },60_000);
});

/** 🔁️ Contract: the successor of a hand-over takes up, through the normal guard and once, the collection that the hand-over cut short or the mark that is passed, only after the process it replaces is gone, bounded and cancellable; without a reason it starts none. */
import {afterAll,describe,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {appendFileSync,existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,statSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {processIdentityForPidV1} from "../../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {testPythonV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {casGuardDiagnosticV1,readLastCasGuardDiagnosticV1} from "../../../../../🗄️cas/🚦️guard/📋️diagnostics/🟦️.ts";
import {createCasGuardV1,resetCasGuardsV1,type CasHostCollectionRequestV1} from "../../../../../🗄️cas/🚦️guard/🟦️.ts";
import type {CasCollectionV1} from "../../../../../🗄️cas/🧹️collector/🟦️.ts";
import {CAS_POLICY_V1,casTextV1} from "../../../../../🗄️cas/🧬️schema/🟦️.ts";
import {REMOTE_CACHE_SERVER_LOCK_V1,remoteCacheServerHolderV1} from "../../../../../🌐️remote-cache/🧹️collector/🟦️.ts";
import {runCacheMaintenanceV1} from "../../🧒️maintenance/🟦️.ts";
import {takeUpCacheCollectionV1} from "../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const scratch:string[]=[],python=testPythonV1();
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

const roomy={partition:"/v",totalBytes:2**42,freeBytes:2**41,role:"cache-host" as const};
const answer:CasCollectionV1={status:"collected",partial:false,dryRun:false,scanned:0,evicted:0,freedBytes:0,busy:0,skipped:0,totals:{needBytes:0} as never,byReason:{} as never};
function store(heldBytes:number):string{
 resetCasGuardsV1();
 const root=mkdtempSync(join(tmpdir(),"take-up-"));scratch.push(root);mkdirSync(join(root,"v1"),{recursive:true});
 writeFileSync(join(root,"v1","usage.json"),JSON.stringify({version:1,bytes:heldBytes,contentBytes:heldBytes,atMs:Date.now()-2000,measuredBytes:heldBytes,measuredContentBytes:heldBytes,measuredAtMs:Date.now()-1000}));
 return root;
}
const record=(root:string,status:string,incomingBytes:number):void=>appendFileSync(join(root,"v1","guard-collections.jsonl"),JSON.stringify(casGuardDiagnosticV1({atMs:Date.now(),trigger:"cap-high",action:"collect-background",role:"cache-host",incomingBytes,usedBytes:1,capBytes:1,freeBytes:1,reserveBytes:1,targetBytes:null,automatic:true,status}))+"\n");
function asking(root:string,capBytes:number){
 const asked:CasHostCollectionRequestV1[]=[];
 return{asked,guard:createCasGuardV1({root,policy:{...CAS_POLICY_V1,capBytes},partition:()=>roomy,offload:async request=>{asked.push(request);return answer;}})};
}

describe("what the successor takes up",()=>{
 test.each(vectors.cases.map(row=>[row.name,row] as const))("%s",async(_name,row)=>{
  const root=store(row.heldBytes),{asked,guard}=asking(root,row.capBytes);
  if(row.started){await guard.enforce();asked.length=0;}
  if(row.last!==null)record(root,row.last.status,row.last.arrivingBytes);
  const taken=await guard.takeUp();await taken?.collection;
  expect<Readonly<{reason:string|null;arrivingBytes:number}>>({reason:taken?.reason??null,arrivingBytes:taken?.incomingBytes??0}).toEqual({reason:row.reason,arrivingBytes:row.arrivingBytes});
  expect(asked.map(request=>request.incomingBytes??0)).toEqual(row.reason===null?[]:[row.arrivingBytes]);
 });
 test.skipIf(!python)("an independent Python model decides every case the same way",()=>{
  const run=Bun.spawnSync([python!,"-I",join(import.meta.dir,"🐍️.py")],{stdin:new TextEncoder().encode(JSON.stringify(vectors)),stdout:"pipe",stderr:"pipe"});
  expect(run.stderr.toString()).toBe("");
  expect(JSON.parse(run.stdout.toString())).toEqual(vectors.cases.map(row=>({reason:row.reason,arrivingBytes:row.arrivingBytes})));
 });
 test("a collection that is running is not started twice",async()=>{
  const root=store(50_000_000_000);let release!:()=>void,calls=0;const held=new Promise<void>(done=>{release=done;});
  const guard=createCasGuardV1({root,policy:{...CAS_POLICY_V1,capBytes:54492397568},partition:()=>roomy,offload:async()=>{calls++;await held;return answer;}});
  const running=guard.enforce();await Bun.sleep(20);
  expect(await guard.takeUp()).toBeUndefined();release();await running;expect(calls).toBe(1);
 });
 test("a refusal recorded while the old process drains does not hide what the cut collection was called for",async()=>{
  const root=store(49740031186);record(root,"collected",999999999);record(root,"failed",613615176);record(root,"failed",143);
  expect(await readLastCasGuardDiagnosticV1(root)).toEqual({status:"failed",incomingBytes:613615176});
  record(root,"idle",7);expect(await readLastCasGuardDiagnosticV1(root)).toEqual({status:"idle",incomingBytes:7});
 });
 test("a second ask starts nothing",async()=>{
  const root=store(50_000_000_000),{asked,guard}=asking(root,54492397568);
  await(await guard.takeUp())!.collection;expect(await guard.takeUp()).toBeUndefined();expect(asked).toHaveLength(1);
 });
});

describe("a predecessor that is cut short",()=>{
 const COUNT=95,BYTES=4096,ARRIVING=4096,EVICTED=17,policy={...CAS_POLICY_V1,capBytes:435200,minimumCapBytes:1,minAgeMs:0,areas:[],sliceShards:256,sliceConcurrency:1};
 test("its cancelled maintenance child leaves a failed row, and the successor frees what that collection was called for",async()=>{
  const root=store(COUNT*BYTES),old=Date.now()/1000-86400;
  for(let index=0;index<COUNT;index++){const digest=createHash("sha256").update(`object ${index}`).digest("hex"),path=join(root,"v1","o",digest.slice(0,2),digest.slice(2));mkdirSync(dirname(path),{recursive:true});writeFileSync(path,new Uint8Array(BYTES).fill(1));utimesSync(path,old+index,old+index);}
  const heldOnDisk=():number=>readdirSync(join(root,"v1","o")).flatMap(shard=>readdirSync(join(root,"v1","o",shard)).map(name=>statSync(join(root,"v1","o",shard,name)).size)).reduce((sum,size)=>sum+size,0);
  const entry=join(root,"hangs.ts"),began=join(root,"began"),leaving=new AbortController();
  writeFileSync(entry,`import {writeFileSync} from "node:fs";writeFileSync(${JSON.stringify(began)},"1");setInterval(()=>{},1000);`);
  const predecessor=createCasGuardV1({root,policy,partition:()=>roomy,offload:async request=>await runCacheMaintenanceV1({job:"collect-store",root:request.root,nowMs:Date.now(),home:root,automatic:true,policy:request.policy},{entry,environment:{},signal:leaving.signal}) as never});
  await predecessor.admit(ARRIVING);
  while(!existsSync(began))await Bun.sleep(20);
  leaving.abort();await predecessor.settle();
  expect(await readLastCasGuardDiagnosticV1(root)).toEqual({status:"failed",incomingBytes:ARRIVING});
  expect(heldOnDisk()).toBe(COUNT*BYTES);
  resetCasGuardsV1();
  const said:string[]=[],successor=createCasGuardV1({root,policy,partition:()=>roomy});
  const collection=await takeUpCacheCollectionV1({guard:successor,predecessor:undefined,signal:AbortSignal.timeout(30_000),pollMilliseconds:10,waitMilliseconds:1000,say:line=>said.push(line)});
  expect(collection?.freedBytes).toBe(EVICTED*BYTES);expect(heldOnDisk()).toBe((COUNT-EVICTED)*BYTES);
  expect(await readLastCasGuardDiagnosticV1(root)).toEqual({status:"collected",incomingBytes:ARRIVING});
  expect(said).toHaveLength(1);
  for(const language of ["en","de"] as const)expect(said[0]).toContain(casTextV1("takeUpCut",language,{usedGib:0,arrivingGib:0}).slice(0,30));
 },60_000);
});

describe("waiting for the process that is replaced",()=>{
 const living=()=>Bun.spawn([process.execPath,"-e","setInterval(()=>{},1000)"],{stdout:"ignore",stderr:"ignore"});
 const locked=(pid:number):string=>{const root=mkdtempSync(join(tmpdir(),"take-up-lock-"));scratch.push(root);const own=processIdentityForPidV1(pid);writeFileSync(join(root,REMOTE_CACHE_SERVER_LOCK_V1),`${own.pid}\n${Date.now()}\n${own.startMs}\n`);return root;};
 const counting=(taken?:unknown)=>{const asks:AbortSignal[]=[];return{asks,guard:{takeUp:async(signal?:AbortSignal)=>{asks.push(signal!);return taken as never;}}};};
 test("the holder of the server lock is the predecessor, and nothing is asked while it lives",async()=>{
  const child=living(),root=locked(child.pid),predecessor=await remoteCacheServerHolderV1(root),{asks,guard}=counting(),said:string[]=[];
  expect(predecessor?.pid).toBe(child.pid);
  const waiting=takeUpCacheCollectionV1({guard,predecessor,signal:new AbortController().signal,pollMilliseconds:20,waitMilliseconds:30_000,say:line=>said.push(line)});
  await Bun.sleep(200);expect(asks).toHaveLength(0);
  child.kill();await child.exited;await waiting;
  expect(asks).toHaveLength(1);expect(said).toEqual([]);
  expect(await remoteCacheServerHolderV1(root)).toBeUndefined();
 });
 test("a predecessor that stays is waited for only so long",async()=>{
  const{asks,guard}=counting(),said:string[]=[];let at=0;
  await takeUpCacheCollectionV1({guard,predecessor:{pid:1,startMs:1},alive:()=>true,now:()=>at+=400,signal:new AbortController().signal,pollMilliseconds:1,waitMilliseconds:1000,say:line=>said.push(line)});
  expect(asks).toHaveLength(0);expect(said).toEqual([casTextV1("takeUpPredecessorStays","en",{seconds:1})+" / "+casTextV1("takeUpPredecessorStays","de",{seconds:1})]);
 });
 test("a cancelled wait asks nothing",async()=>{
  const{asks,guard}=counting(),leaving=new AbortController();setTimeout(()=>leaving.abort(),50);
  await takeUpCacheCollectionV1({guard,predecessor:{pid:1,startMs:1},alive:()=>true,signal:leaving.signal,pollMilliseconds:10,waitMilliseconds:30_000,say:()=>{}});
  expect(asks).toHaveLength(0);
 });
 test("the signal reaches the collection it starts",async()=>{
  const leaving=new AbortController(),{asks,guard}=counting({reason:"mark",usedBytes:1,incomingBytes:0,collection:Promise.resolve(answer)});
  expect(await takeUpCacheCollectionV1({guard,predecessor:undefined,signal:leaving.signal,pollMilliseconds:1,waitMilliseconds:1,say:()=>{}})).toBe(answer);
  expect(asks).toEqual([leaving.signal]);
 });
 test("the cache server asks only as a successor, after its listener is up, with the predecessor read before it opens",()=>{
  const source=readFileSync(join(import.meta.dir,"..","..","🟦️.ts"),"utf8"),at=(text:string):number=>source.indexOf(text);
  expect(at('const predecessor=successor?await remoteCacheServerHolderV1(')).toBeGreaterThan(-1);
  expect(at('const predecessor=successor?')).toBeLessThan(at("await open()"));
  expect(at('type:"listening"')).toBeLessThan(at("takingUp=successor?takeUpCacheCollectionV1("));
  expect(at('const successor=context.environment.SEMIO_SIDECAR_SUCCESSOR==="1"')).toBeLessThan(at("settleSidecarSuccessorV1(process.env)"));
 });
});

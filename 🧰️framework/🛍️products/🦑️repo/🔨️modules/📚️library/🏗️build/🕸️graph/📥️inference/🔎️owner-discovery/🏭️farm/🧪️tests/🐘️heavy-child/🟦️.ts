/** 🐘️ Contract: a giant owner discovered in a child process of its own answers the same admission facts and the same observed rows as its discovery in the parent, the child is closed after its answer (one giant at a time, the memory goes back to the operating system), the child is booked in the memory plan at the peak a giant measured, and a plan without room, a farm that is off or a child that cannot answer rejects with a typed code so the caller discovers the owner itself.
 * @see ../../🟨️.mjs `ownerFactsHeavyV1` */
import {expect,test,afterAll} from "bun:test";
import {spawn as nodeSpawn} from "node:child_process";
import {readdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {Database} from "bun:sqlite";
import {readBuildOwnerRegistryV1} from "../../../../../🚪️admission/🟦️.ts";
import {ownerRegistryDigestV1} from "../../../../../🧾️registry-reads/🟨️.mjs";
import {loadedGraphAdmissionFormatV1} from "../../../../../🔐️authority/🟦️.ts";
import * as producer from "../../../../🟨️.mjs";
import {captureObservedSourceInputsV1,withObservationRoundV1} from "../../../../../../👁️observation/🟨️.mjs";
import {OWNER_FARM_V1,closeOwnerHeavyFarmV1,ownerFactsHeavyV1,ownerHeavyStateV1} from "../../🟨️.mjs";
import {withBuildGraphStagingV1} from "../../../../../../📥️inputs/💾️storage/🟨️.mjs";
import {scratchHomeV1,withScratchDirectoryV1} from "../../../../../../../../../../../🔨️modules/🏃️process/🧹️scratch/🟦️.ts";
import {discoverBuildOwnerAdmissionFactsV1 as discoverFixture} from "./👷️fixture.ts";
import nativeCase from "./🔣️.json" with {type:"json"};

const root=process.cwd(),registry=readBuildOwnerRegistryV1(JSON.parse(producer.readBuildOwnerRegistrySourceV1(root,"current")));
const owner=registry.owners.find(row=>row.name==="@semio-tech/framework-renderer-react")??registry.owners[0]!;
const request=(epoch:string)=>({owner:owner.name,targets:[] as string[],inputs:[] as string[],selection:{kind:"all"},registryDigest:ownerRegistryDigestV1(registry),format:loadedGraphAdmissionFormatV1,epoch});
const granted={workers:1,release:()=>undefined};
afterAll(()=>closeOwnerHeavyFarmV1(root));

test("the owner worker returns source observations while its private receipt storage is retired",async()=>withScratchDirectoryV1("owner-fixture",async workspaceRoot=>{
 const fixture=nativeCase.fixture,declared=readBuildOwnerRegistryV1(fixture.registry);
 writeFileSync(join(workspaceRoot,"📋️build-owners.json"),JSON.stringify(fixture.registry));
 writeFileSync(join(workspaceRoot,"owner.txt"),fixture.source);
 const observed=()=>withObservationRoundV1(()=>captureObservedSourceInputsV1(()=>discoverFixture(undefined,undefined,undefined,{workspaceRoot}),undefined,false));
 expect(()=>discoverFixture(undefined,undefined,undefined,{workspaceRoot})).toThrow(nativeCase.refusal);
 const here=await withScratchDirectoryV1("owner-oracle",directory=>withBuildGraphStagingV1({root:directory},observed),{root});
 let pid:number|undefined;
 const spawn=(command:string,args:string[],options:never)=>{const child=nodeSpawn(command,args,options);pid=child.pid;return child;};
 const there=await ownerFactsHeavyV1(workspaceRoot,{...request("fixture"),owner:"fixture",registryDigest:ownerRegistryDigestV1(declared)},{module:fileURLToPath(new URL("./👷️fixture.ts",import.meta.url)),reserve:()=>granted,spawn});
 expect(there.facts).toEqual({source:fixture.source});
 expect(there.facts).toEqual(here.value);
 const database=new Database(":memory:");
 try{
  const rows=database.query("select json_extract(value,'$.kind') kind,json_extract(value,'$.path') path from json_each(?1)").all(JSON.stringify(there.rows));
  expect(rows).toEqual([{kind:"file",path:join(workspaceRoot,"owner.txt")}]);
  expect(there.rows).toEqual(here.observations);
 }finally{database.close();}
 expect(pid).toBeDefined();
 expect(readdirSync(scratchHomeV1({root:workspaceRoot})).filter(name=>name.startsWith(`${pid}-${nativeCase.scratchPrefix}-`))).toEqual([]);
},{root}),30000);

test("a child answers under the registry its parent settled from a held snapshot, and refuses without it",async()=>withScratchDirectoryV1("owner-settled",async workspaceRoot=>{
 const row=nativeCase.settled,disk=readBuildOwnerRegistryV1(row.onDisk),settled=readBuildOwnerRegistryV1(row.settled);
 writeFileSync(join(workspaceRoot,"📋️build-owners.json"),JSON.stringify(row.onDisk));
 writeFileSync(join(workspaceRoot,"owner.txt"),nativeCase.fixture.source);
 expect(ownerRegistryDigestV1(settled)).not.toBe(ownerRegistryDigestV1(disk));
 const module=fileURLToPath(new URL("./👷️fixture.ts",import.meta.url)),ask={...request("settled"),owner:row.owner,registryDigest:ownerRegistryDigestV1(settled)};
 await expect(ownerFactsHeavyV1(workspaceRoot,ask,{module,reserve:()=>granted})).rejects.toThrow(row.refusal);
 const answer=await ownerFactsHeavyV1(workspaceRoot,{...ask,registrySource:JSON.stringify(row.settled)},{module,reserve:()=>granted});
 expect(answer.facts).toEqual({source:nativeCase.fixture.source});
},{root}),30000);

test("the native owner returns the same admission without a writable shared graph",async()=>{
 const native=registry.owners.find(row=>row.name===nativeCase.owner);
 if(!native)throw Error("Declared native owner required");
 const targets=[nativeCase.target],selection={kind:"tasks" as const,tasks:[{project:nativeCase.owner,target:nativeCase.target}]};
 const oracle=Bun.spawn([process.execPath,fileURLToPath(new URL("./👷️oracle.ts",import.meta.url))],{cwd:root,stdout:"pipe",stderr:"inherit"});
 const baseline=await new Response(oracle.stdout).text();
 expect(await oracle.exited).toBe(0);
 const here=JSON.parse(baseline) as {value:unknown;observations:readonly unknown[]};
 let pid:number|undefined;
 const spawn=(command:string,args:string[],options:never)=>{const child=nodeSpawn(command,args,options);pid=child.pid;return child;};
 const there=await ownerFactsHeavyV1(root,{...request("native"),owner:native.name,targets,selection},{reserve:()=>granted,spawn});
 expect(JSON.stringify(there.facts)).toBe(JSON.stringify(here.value));
 const database=new Database(":memory:");
 try{
  const rows=database.query("with a as (select value,count(*) n from json_each(?1) group by value), b as (select value,count(*) n from json_each(?2) group by value) select (select count(*) from (select * from a except select * from b))+(select count(*) from (select * from b except select * from a)) as different").get(JSON.stringify(here.observations),JSON.stringify(there.rows));
  expect(rows).toEqual({different:0});
 }finally{database.close();}
 expect(pid).toBeDefined();
 expect(readdirSync(scratchHomeV1({root})).filter(name=>name.startsWith(`${pid}-${nativeCase.scratchPrefix}-`))).toEqual([]);
 closeOwnerHeavyFarmV1(root);
},240000);

test("the child answers the same facts and the same rows as the parent, and is gone once its farm is closed",async()=>{
 await producer.libraryBootstrap;producer.prepareSourceAnalysesV1();
 const here=await withObservationRoundV1(()=>captureObservedSourceInputsV1(()=>producer.discoverBuildOwnerAdmissionFactsV1(owner,[],registry,{workspaceRoot:root,selection:{kind:"all"},nativeCache:new Map(),nativeClosures:new Map(),preparationControl:{advance:async()=>{}}},[]),undefined,false));
 const children:{pid:number;exited:boolean}[]=[];
 const spawn=(command:string,args:string[],options:never)=>{const child=nodeSpawn(command,args,options),row={pid:child.pid!,exited:false};children.push(row);child.on("exit",()=>{row.exited=true;});return child;};
 const there=await ownerFactsHeavyV1(root,request("e1"),{reserve:()=>granted,spawn}) as {facts:unknown;rows:readonly unknown[]};
 expect(JSON.stringify(there.facts)).toBe(JSON.stringify(here.value));
 const key=(row:unknown)=>JSON.stringify(row),left=here.observations.map(key).sort(),right=there.rows.map(key).sort();
 expect(right.length).toBe(left.length);expect(right).toEqual(left);
 expect(children.length).toBe(1);closeOwnerHeavyFarmV1(root);
 for(let wait=0;wait<100&&!children[0]!.exited;wait++)await Bun.sleep(50);
 expect(children[0]!.exited).toBe(true);
},180000);

test("giants run concurrently up to the granted children, are booked once at the measured peak, and a child is reused by the next giant",async()=>{
 let live=0,peak=0,spawned=0,booked:number[]=[],wanted=0;const spawn=(command:string,args:string[],options:never)=>{const child=nodeSpawn(command,args,options);spawned++;live++;peak=Math.max(peak,live);child.on("exit",()=>{live--;});return child;};
 const reserve=(count:number,options:{policy:{childBytes:number}})=>{booked.push(options.policy.childBytes);wanted=count;return{...granted,workers:2};};
 try{
  const answers=await Promise.all([ownerFactsHeavyV1(root,request("a"),{reserve:reserve as never,spawn}),ownerFactsHeavyV1(root,request("b"),{reserve:reserve as never,spawn})]);
  expect(answers.length).toBe(2);expect(JSON.stringify((answers[0] as {facts:unknown}).facts)).toBe(JSON.stringify((answers[1] as {facts:unknown}).facts));
  await ownerFactsHeavyV1(root,request("c"),{reserve:reserve as never,spawn});
  expect(booked).toEqual([OWNER_FARM_V1.heavyChildBytes]);expect(wanted).toBe(OWNER_FARM_V1.maximumHeavyChildren);
  expect(peak).toBe(2);expect(spawned).toBe(2);expect(ownerHeavyStateV1(root)?.peak).toBe(2);
 }finally{closeOwnerHeavyFarmV1(root);}
 expect(OWNER_FARM_V1.heavyChildBytes).toBeGreaterThanOrEqual(3.5*1024**3);expect(OWNER_FARM_V1.heavyRows).toBe(50000);
},240000);

test("a plan without room, a farm that is off and an aborted request reject with a typed code and start no child",async()=>{
 let started=0;const spawn=(command:string,args:string[],options:never)=>{started++;return nodeSpawn(command,args,options);};
 await expect(ownerFactsHeavyV1(root,request("n"),{reserve:()=>({workers:0,release:()=>undefined}),spawn})).rejects.toMatchObject({code:"OWNER_FARM_HEAVY_REFUSED"});
 await expect(ownerFactsHeavyV1(root,request("o"),{environment:{[OWNER_FARM_V1.environment]:OWNER_FARM_V1.disabledValue},spawn})).rejects.toMatchObject({code:"OWNER_FARM_HEAVY_OFF"});
 const stop=new AbortController();stop.abort(new Error("stopped"));
 await expect(ownerFactsHeavyV1(root,request("p"),{reserve:()=>granted,spawn,signal:stop.signal})).rejects.toThrow("stopped");
 expect(started).toBe(0);
});

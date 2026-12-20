import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,realpathSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {OFFLOAD_POLICY_V1} from "../../📐️policy/🟦️.ts";
import {beginFleetFirstUnitV1,fleetFirstEnabledV1,fleetFirstInFlightV1,fleetFirstPlacementV1,fleetFirstReceivedV1,fleetFirstUnitV1,noteBuildUnitV1} from "../../🥇️fleet-first/🟦️.ts";
import {writeOffloadMemoV1,writeUnitCostV1} from "../../🚦️admission/🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const answer=(row:Record<string,unknown>)=>{const {name:_,expect:__,...input}=row,result=fleetFirstPlacementV1(input as never);return[result.place,result.reason,result.trigger??null,result.worker??null];};

test("the fleet-first placement follows the language-neutral vectors",()=>{
 for(const row of vectors.cases)expect(answer(row),row.name).toEqual(row.expect);
});

test("the fleet-first placement agrees with an independent Python model, also over generated combinations",()=>{
 const rows:Record<string,unknown>[]=[...vectors.cases];
 for(const pressure of [undefined,"normal","warn","critical"])for(const spareMegabytes of [undefined,0,4095,4096,7000,8191,8192])for(const buildUnits of [undefined,0,63,64])for(const costMilliseconds of [undefined,0,999,1000,7999,8000,13000])for(const inputBytes of [undefined,0,100000000])for(const peakMegabytes of [1,768,5000,8000])for(const workers of [[],[{origin:"b",idleSlots:0,concurrency:4}],[{origin:"b",idleSlots:3,concurrency:4},{origin:"a",idleSlots:6,concurrency:8},{origin:"c",idleSlots:1,concurrency:1}]])rows.push({name:"g",pressure,spareMegabytes,buildUnits,costMilliseconds,inputBytes,peakMegabytes,overheadMilliseconds:8000,workers});
 for(const pressure of [undefined,"normal","warn"])for(const loadPerCore of [undefined,0.5,0.99,1,2.5])for(const inFlight of [undefined,0,19,20,30])for(const received of [undefined,false,true])for(const buildUnits of [undefined,64])for(const workers of [[],[{origin:"b",idleSlots:20,concurrency:20}],[{origin:"b",idleSlots:10,concurrency:10},{origin:"a",idleSlots:10,concurrency:10}]])rows.push({name:"h",pressure,loadPerCore,inFlight,received,buildUnits,peakMegabytes:768,overheadMilliseconds:8000,workers});
 const result=spawnSync(testPythonV1()??"python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify({policy:OFFLOAD_POLICY_V1.fleetFirst,cases:rows}),encoding:"utf8",maxBuffer:1<<26});
 expect(result.status,result.stderr).toBe(0);
 const model=JSON.parse(result.stdout) as unknown[];
 expect(model.length).toBe(rows.length);
 for(const [index,row] of rows.entries())expect(answer(row),JSON.stringify(row)).toEqual(model[index] as never);
});

test("the build unit counter counts appended units and starts again after an idle window",()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-fleet-first-"));
 try{
  expect([1,2,3].map(()=>noteBuildUnitV1(root,Date.now()))).toEqual([1,2,3]);
  const old=(Date.now()-OFFLOAD_POLICY_V1.fleetFirst.buildIdleMilliseconds-1000)/1000;utimesSync(join(root,"offload-build-units.count"),old,old);
  expect(noteBuildUnitV1(root,Date.now())).toBe(1);
  expect(noteBuildUnitV1(join(root,"missing","deep"))).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the rule is on except when the environment says off",()=>{
 expect(fleetFirstEnabledV1({})).toBe(true);
 expect(fleetFirstEnabledV1({[OFFLOAD_POLICY_V1.fleetFirst.environment]:OFFLOAD_POLICY_V1.fleetFirst.off})).toBe(false);
});

test("claims of units on the fleet are counted while their process lives and released by their owner",()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-fleet-first-"));
 try{
  expect(fleetFirstInFlightV1(root)).toBe(0);
  const first=beginFleetFirstUnitV1(root),second=beginFleetFirstUnitV1(root);
  expect(fleetFirstInFlightV1(root)).toBe(2);
  first();expect(fleetFirstInFlightV1(root)).toBe(1);
  writeFileSync(join(root,OFFLOAD_POLICY_V1.fleetFirst.inFlightDirectory,"2147483646-dead"),"");
  expect(fleetFirstInFlightV1(root),"a dead process's claim never counts and is removed").toBe(1);
  second();second();expect(fleetFirstInFlightV1(root)).toBe(0);
  expect(beginFleetFirstUnitV1(join(root,"missing","deep"))()).toBeUndefined();
  expect(fleetFirstInFlightV1(join(root,"missing"))).toBe(0);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a unit received from another machine is recognised by its environment",()=>{
 const first=OFFLOAD_POLICY_V1.fleetFirst;
 expect(fleetFirstReceivedV1({})).toBe(false);
 expect(fleetFirstReceivedV1({[first.receivedEnvironment]:first.received})).toBe(true);
});

test("a unit asks the scheduler's workers: it goes on a machine under load, to a worker with room only, never when received or switched off",async()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"semio-fleet-first-"))),first=OFFLOAD_POLICY_V1.fleetFirst,property=OFFLOAD_POLICY_V1.property;
 const worker=(origin:string,extra:Record<string,unknown>={})=>({origin,concurrency:10,running:0,draining:false,headroom:true,properties:[{name:property.format,value:property.formatValue}],...extra});
 const environment={SEMIO_WORKSPACE_ROOT:root,SEMIO_REMOTE_EXECUTION_ENDPOINT:"grpc://192.0.2.1:8980",SEMIO_REMOTE_EXECUTION_SCHEDULER:"http://192.0.2.1:8981"};
 let clock=1_000_000_000;
 const ask=async(workers:unknown[],extra:Record<string,string>={},crate="c",pressure="warn")=>{
  clock+=3_600_000;writeOffloadMemoV1(root,"memory",{atMs:clock,pressure,spareMegabytes:64000});
  return fleetFirstUnitV1({environment:{...environment,...extra},root,crate,peakMegabytes:768,loadPerCore:0,ports:{now:()=>clock,fleet:{fetch:(async()=>new Response(JSON.stringify({workers,counters:{}}))) as unknown as typeof fetch}}});
 };
 try{
  expect(await ask([worker("g1-m01"),worker("g1-m02",{headroom:false}),worker("g1-m03",{draining:true}),worker("g1-m04",{running:10}),worker("g1-m05",{properties:[]})]),"only a worker with room, slots and the format counts").toMatchObject({place:"remote",reason:"fleet-first",trigger:"pressure",worker:"g1-m01"});
  expect((await ask([worker("g1-m02",{headroom:false}),worker("g1-m04",{running:10})]))?.reason).toBe("no-headroom");
  expect(await ask([worker("g1-m01")],{[first.receivedEnvironment]:first.received})).toMatchObject({place:"local",reason:"received"});
  expect(await ask([worker("g1-m01")],{[first.environment]:first.off})).toBeUndefined();
  expect(await ask([worker("g1-m01")],{SEMIO_REMOTE_EXECUTION_SCHEDULER:"",SEMIO_REMOTE_EXECUTION_ENDPOINT:""}),"no scheduler published: the ordinary gate decides").toBeUndefined();
  writeUnitCostV1(root,"cheap",100);
  expect((await ask([worker("g1-m01")],{},"cheap"))?.reason,"a recorded cost below the round trip stays").toBe("cheap");
  const release=beginFleetFirstUnitV1(root);
  expect((await ask([worker("g1-m01",{concurrency:1})]))?.reason,"the unit in flight takes the only idle slot").toBe("no-headroom");
  release();
  expect((await ask([worker("g1-m01")],{},"c","normal"))?.reason,"a calm machine and a small build keep the unit").toBe("calm");
 }finally{rmSync(root,{recursive:true,force:true});}
});

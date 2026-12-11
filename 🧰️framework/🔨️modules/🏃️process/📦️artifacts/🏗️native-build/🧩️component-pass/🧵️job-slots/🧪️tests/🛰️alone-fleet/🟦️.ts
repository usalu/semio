/** 🛰️ Contract: a pass whose final can go to a free worker starts on that fleet slot at once, also while a lone local compile holds the whole parent grant; when the parent grant truly lacks room for the small fleet footprint the pass says so (`grant`, `fleet-grant`) instead of claiming that a worker slot is free and waiting. The expected routes come from the independent Python oracle.
 * @see ./🐍️oracle/🐍️.py
 * @see ./🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import * as jobs from "../../🟦️.ts";
import fixture from "./🔣️.json";

const oracle=fileURLToPath(new URL("./🐍️oracle/🐍️.py",import.meta.url));
const result=spawnSync(testPythonV1()??"python3",["-I",oracle],{input:JSON.stringify(fixture),encoding:"utf8"});
if(result.status!==0)throw Error(result.stderr);
const expected=JSON.parse(result.stdout) as {during:"fleet"|"wait";reason?:jobs.FleetJobReasonV1;free?:number}[];
const settle=()=>new Promise<void>(resolve=>setTimeout(resolve,4));

fixture.cases.forEach((row,index)=>test(row.name,async()=>{
 const memory=new jobs.ParentComponentMemoryV1(row.grantMegabytes,0,{ceilingMegabytes:100000,waitMilliseconds:600000,refresh:()=>undefined,declare:()=>undefined,exact:true});
 const sample=async()=>({availableMegabytes:100000,ownedMegabytes:0,pressure:"normal" as const});
 const slots:Record<string,jobs.PassJobSlotV1>={},events:jobs.FleetJobEventV1[]=[],finish=new Map<string,()=>void>();
 let reads=0,clock=0;
 const work=jobs.runPassesInJobSlotsV1([{target:"wasm32-wasip2",name:"A"},{target:"wasm32-wasip2",name:"B"}],{jobs:4,check:()=>{clock+=1000;},parentMemory:memory,
  local:{maximum:2,floorMegabytes:0,peak:()=>fixture.peakMegabytes,footprintMegabytes:fixture.footprintMegabytes,sample,pollMilliseconds:1,progressMilliseconds:0,now:()=>clock},
  fleet:{maximum:4,slots:async()=>reads++<row.blindReads?0:row.slots,footprintMegabytes:fixture.footprintMegabytes,floorMegabytes:0,sample,pollMilliseconds:0,progressMilliseconds:0,now:()=>clock,report:(_pass,event)=>events.push(event)},
  run:(pass,slot)=>{const name=(pass as unknown as {name:string}).name;slots[name]=slot;return name==="A"?new Promise<void>(resolve=>finish.set(name,resolve)):Promise.resolve();}});
 for(let step=0;step<60;step++)await settle();
 const want=expected[index]!;
 expect(slots.A).toBe("local");
 if(want.during==="fleet")expect(slots.B).toBe("fleet");
 else{
  expect(slots.B).toBeUndefined();
  if(want.reason!==undefined){
   const wait=events.find(event=>event.kind==="waiting")!;
   expect(wait.waitsFor).toBe("grant");expect(wait.fleetReason).toBe(want.reason);expect(wait.freeMegabytes).toBe(want.free!);
   const text=jobs.describeFleetComponentJobsV1("waiting",{pass:"B",running:wait.running,slots:wait.slots??0,footprint:wait.footprintMegabytes,peak:wait.peakMegabytes,free:wait.freeMegabytes,floor:wait.floorMegabytes,waitsFor:wait.waitsFor!,reason:wait.fleetReason!,localReason:"local-memory"});
   expect(text).toMatch(/waits for room in the parent grant, not for a worker/u);expect(text).toMatch(/wartet auf Platz in der übergeordneten Zuteilung/u);expect(text).not.toMatch(/a worker slot is free and/u);
  }
 }
 finish.get("A")!();await work;
 expect(slots.B).toBeDefined();
}));

test("a worker placement that failed tells the requeue in both languages",()=>{
 const text=jobs.describeFleetComponentJobsV1("requeued",{pass:"B"});
 expect(text).toMatch(/could not place its final on a worker/u);expect(text).toMatch(/Endstück nicht auf einem Worker platzieren/u);
});

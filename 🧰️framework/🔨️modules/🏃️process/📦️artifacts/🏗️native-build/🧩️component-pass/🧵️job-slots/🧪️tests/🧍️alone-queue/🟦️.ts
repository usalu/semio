/** 🧍️ Contract: a component pass that waits to run alone waits only for the passes of its own build. Unrelated programs of the machine never delay it, it starts within a bound even when its own build's passes never end, later passes queue behind it, and every wait prints its reason at once and again at the progress interval, in English and German. The start times come from the independent Python oracle.
 * @see ./🐍️oracle/🐍️.py
 * @see ./🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import * as jobs from "../../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const python=Bun.which("python3")??Bun.which("python")??"python3",oracle=fileURLToPath(new URL("./🐍️oracle/🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as Record<string,Record<string,number>>;})();
const settle=()=>new Promise<void>(resolve=>setTimeout(resolve,4));

for(const row of fixture.cases)test(`case ${row.name}: every pass starts when the oracle says`,async()=>{
 let clock=0;
 const memory=new jobs.ParentComponentMemoryV1(fixture.grantMegabytes,fixture.baselineMegabytes,{ceilingMegabytes:fixture.ceilingMegabytes,waitMilliseconds:600000,refresh:()=>undefined,declare:()=>undefined,exact:true});
 const sample=async()=>row.unrelatedWork?{availableMegabytes:100,ownedMegabytes:0,pressure:"warn" as const}:{availableMegabytes:100000,ownedMegabytes:0,pressure:"normal" as const};
 const starts:Record<string,number>={},finish=new Map<string,()=>void>(),events:{pass:string;kind:string;reason:string;at:number}[]=[];
 const passes=row.passes.map(pass=>({target:"wasm32-wasip2",name:pass.name}));
 const work=jobs.runPassesInJobSlotsV1(passes,{jobs:4,check:()=>undefined,parentMemory:memory,local:{maximum:4,peak:pass=>row.passes.find(p=>p.name===pass.name)!.peakMegabytes,floorMegabytes:0,sample,pollMilliseconds:1,progressMilliseconds:100000,now:()=>clock,report:(pass,event)=>events.push({pass:pass.name,kind:event.kind,reason:event.reason,at:clock})},run:pass=>new Promise<void>(resolve=>{starts[pass.name]=clock;finish.set(pass.name,resolve);})});
 const horizon=Math.max(...row.passes.map(pass=>pass.endsAtMilliseconds??fixture.boundMilliseconds+100000))+fixture.stepMilliseconds*3;
 let settled=false;void work.then(()=>{settled=true;},()=>{settled=true;});
 await settle();
 while(!settled&&clock<=horizon){
  for(const pass of row.passes)if(pass.endsAtMilliseconds!==null&&pass.endsAtMilliseconds<=clock&&starts[pass.name]!==undefined&&finish.has(pass.name)){finish.get(pass.name)!();finish.delete(pass.name);}
  await settle();await settle();
  clock+=fixture.stepMilliseconds;
 }
 while(!settled){for(const [name,end] of [...finish]){finish.delete(name);end();}await settle();}
 await work;
 expect(starts).toEqual(expected[row.name]!);
 const alone=events.filter(event=>event.pass==="B"&&event.kind==="waiting");
 if(row.passes.length>1&&row.name!==undefined&&expected[row.name]!.B!>0){
  expect(alone.length).toBeGreaterThan(0);
  expect(alone[0]!.at).toBe(0);
  expect(alone.every(event=>event.reason==="local-alone-wait")).toBe(true);
  expect(events.filter(event=>event.kind==="alone").map(event=>event.reason)).toEqual([expected[row.name]!.B===fixture.boundMilliseconds?"local-alone-bound":"local-alone"]);
 }
});

test("the waiting and the bound name their reason in both languages",()=>{
 const text=jobs.describeLocalComponentJobsV1("waiting",{pass:"wasm32-wasip2",running:1,peak:2800,free:1150,floor:0,reason:"local-alone-wait"});
 expect(text).toMatch(/other programs on this machine do not delay it/u);
 expect(text).toMatch(/andere Programme dieser Maschine halten es nicht auf/u);
 const bound=jobs.describeLocalComponentJobsV1("alone",{pass:"wasm32-wasip2",required:2800,peak:2650,reason:"local-alone-bound"});
 expect(bound).toMatch(/did not end within 10 minutes/u);
 expect(bound).toMatch(/nicht innerhalb von 10 Minuten/u);
});

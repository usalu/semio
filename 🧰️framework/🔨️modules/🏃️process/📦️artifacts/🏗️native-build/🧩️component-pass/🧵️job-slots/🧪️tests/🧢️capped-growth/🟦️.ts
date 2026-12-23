/** 🧢️ Contract: a pass forecasts no more than this machine can ever grant: it counts fewer compiles at once, down to one, and then completes under its grant; when not even one fits it is refused at once in both languages instead of asking again and again. Equal to an independent Python model.
 * @see ../../🟦️.ts (`fittingPassPeakV1`, `runPassesInJobSlotsV1`)
 * @see ./🐍️.py */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{join}from"node:path";
import*as jobs from"../../🟦️.ts";
import fixture from"./🔣️.json"with{type:"json"};

const sample=async()=>({availableMegabytes:8000,ownedMegabytes:0,pressure:"normal"as const});

test("the Python model gives the same results",()=>{
 const run=spawnSync(Bun.which("python3")??"python",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual(fixture.cases.map(row=>row.result));
});

for(const row of fixture.cases)test(row.name,async()=>{
 const largest=[...row.finals].sort((left,right)=>right-left),fit=jobs.fittingPassPeakV1(units=>largest.slice(0,units).reduce((sum,value)=>sum+value,0),row.units,row.room);
 const asks:number[]=[];let completed=0,refusal:unknown;
 const memory=new jobs.ParentComponentMemoryV1(row.grant,row.baseline,{ceilingMegabytes:row.ceiling,waitMilliseconds:5000,refresh:()=>undefined,declare:()=>undefined,acquire:async extra=>{asks.push(extra);return{release:()=>undefined,megabytes:extra};}});
 try{await jobs.runPassesInJobSlotsV1([{target:"wasm32-wasip2"}],{jobs:1,check:()=>undefined,parentMemory:memory,local:{maximum:1,peak:()=>fit.megabytes,floorMegabytes:0,sample,pollMilliseconds:1},run:async()=>{completed++;}});}
 catch(error){refusal=error;}
 expect({units:fit.units,megabytes:fit.megabytes,outcome:completed?"completed":"refused",asks}).toEqual(row.result);
 if(row.result.outcome==="refused")expect((refusal as Error).message).toMatch(/Component build needs.* \/ .*Komponentenbau/su);
});

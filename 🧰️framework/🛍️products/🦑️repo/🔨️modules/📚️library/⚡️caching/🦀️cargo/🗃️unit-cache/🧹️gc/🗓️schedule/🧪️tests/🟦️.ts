import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createUnitRetirementScheduleV1,squeezedUnusedMillisecondsV1,type UnitRetirementFactsV1} from "../🟦️.ts";
import {boundedUnitsV1} from "../../🪢️supersession/🟦️.ts";

const G=1073741824,directories:string[]=[],root=()=>{const directory=mkdtempSync(join(tmpdir(),"unit-retirement-schedule-"));directories.push(directory);return directory;};
afterAll(()=>{for(const directory of directories)rmSync(directory,{recursive:true,force:true});});

const calm:UnitRetirementFactsV1={usedBytes:20*G,capBytes:100*G,freeBytes:400*G,reserveBytes:74*G};

function harness(initial:UnitRetirementFactsV1,start:number,lastRunMs?:number){
 let at=start,facts=initial;const lines:string[]=[],runs:{at:number;interval:number}[]=[];let release:(()=>void)|undefined,fail=false;
 const schedule=createUnitRetirementScheduleV1({root:root(),workspace:"/workspace",say:line=>lines.push(line),now:()=>at,facts:async()=>facts,lastRunMs,retire:async(_root,nowMs,_signal,options)=>{runs.push({at:nowMs,interval:options.intervalMilliseconds});if(fail)throw Error("disk gone");await new Promise<void>(done=>{release=done;});return 7;}});
 return {schedule,lines,runs,at:(value:number)=>{at=value;},facts:(value:UnitRetirementFactsV1)=>{facts=value;},release:()=>release?.(),fail:()=>{fail=true;}};
}

test("with no pass ever recorded the schedule is due at once, runs the product pass with its interval lifted and tells why in both languages",async()=>{
 const run=harness(calm,1_000_000);
 expect(await run.schedule.tick()).toBe("interval");
 run.release();await run.schedule.settle();
 expect(run.runs).toEqual([{at:1_000_000,interval:0}]);
 expect(run.lines).toHaveLength(1);
 expect(run.lines[0]).toContain("Unit cache retirement started (scheduled)");
 expect(run.lines[0]).toContain("7 entries retired");
 expect(run.lines[0]).toContain("Ausmusterung des Einheiten-Caches gestartet (planmäßig)");
 expect(run.lines[0]).toContain("7 Einträge ausgemustert");
});

test("while a pass runs, inside the cooldown and before the interval nothing starts, pressure starts one after the cooldown, the interval another",async()=>{
 const run=harness(calm,1_000_000,1_000_000-30_000);
 expect(await run.schedule.tick()).toBeUndefined();
 run.at(1_000_000+35_000);run.facts({...calm,usedBytes:95*G});
 expect(await run.schedule.tick()).toBe("high-watermark");
 expect(await run.schedule.tick()).toBeUndefined();
 run.release();await run.schedule.settle();
 run.at(1_000_000+35_000+30_000);run.facts({...calm,freeBytes:76*G});
 expect(await run.schedule.tick()).toBeUndefined();
 run.at(1_000_000+35_000+61_000);
 expect(await run.schedule.tick()).toBe("reserve");
 run.release();await run.schedule.settle();
 run.facts(calm);run.at(1_000_000+35_000+61_000+599_000);
 expect(await run.schedule.tick()).toBeUndefined();
 run.at(1_000_000+35_000+61_000+600_000);
 expect(await run.schedule.tick()).toBe("interval");
 run.release();await run.schedule.settle();
 expect(run.runs.map(row=>row.at)).toEqual([1_035_000,1_096_000,1_696_000]);
});

test("the last pass is read from the stamp the product pass writes, so a collector that ran a minute ago holds the schedule back",async()=>{
 const directory=root(),stamp=join(directory,"retire.stamp"),at=Date.now();writeFileSync(stamp,String(at));utimesSync(stamp,(at-120_000)/1000,(at-120_000)/1000);
 const lines:string[]=[],schedule=createUnitRetirementScheduleV1({root:directory,workspace:"/workspace",say:line=>lines.push(line),now:()=>at,facts:async()=>calm,retire:async()=>0});
 expect(await schedule.tick()).toBeUndefined();
});

test("a failing pass is told in both languages, never thrown, and the schedule waits for its next due time",async()=>{
 const run=harness(calm,5_000_000);run.fail();
 expect(await run.schedule.tick()).toBe("interval");await run.schedule.settle();
 expect(run.lines[0]).toContain("unit cache retirement failed: disk gone");
 expect(run.lines[0]).toContain("Ausmusterung des Einheiten-Caches fehlgeschlagen: disk gone");
 run.at(5_000_000+30_000);expect(await run.schedule.tick()).toBeUndefined();
});

test("facts that cannot be read leave the schedule idle instead of running on a guess",async()=>{
 const schedule=createUnitRetirementScheduleV1({root:root(),workspace:"/workspace",say:()=>{},now:()=>1,facts:async()=>{throw Error("no partition");},retire:async()=>0});
 expect(await schedule.tick()).toBeUndefined();
});

const pressed:UnitRetirementFactsV1={usedBytes:95*G,capBytes:100*G,freeBytes:400*G,reserveBytes:74*G};

function futileRun(){
 let at=10_000_000;const lines:string[]=[],relieved:number[]=[],runs:number[]=[];let facts=pressed;
 const schedule=createUnitRetirementScheduleV1({root:root(),workspace:"/workspace",say:line=>lines.push(line),now:()=>at,facts:async()=>facts,lastRunMs:0,retire:async(_root,nowMs)=>{runs.push(nowMs);return 0;},relieve:async()=>{relieved.push(at);}});
 return {schedule,lines,relieved,runs,advance:(milliseconds:number)=>{at+=milliseconds;},facts:(value:UnitRetirementFactsV1)=>{facts=value;}};
}

test("a pressure pass that retires nothing asks the cache store to collect, is told in both languages and is not repeated every minute: the wait doubles up to the interval",async()=>{
 const run=futileRun(),gaps:number[]=[];let last=run.runs.at(-1);
 for(let tick=0;tick<24*60*4;tick++){
  const before=run.runs.length;await run.schedule.tick();await run.schedule.settle();
  if(run.runs.length>before){if(last!==undefined)gaps.push(run.runs.at(-1)!-last);last=run.runs.at(-1);}
  run.advance(15_000);
 }
 expect(gaps.slice(0,7)).toEqual([120_000,240_000,480_000,600_000,600_000,600_000,600_000].map((gap,index)=>Math.ceil(gap/15_000)*15_000));
 expect(run.runs.length).toBeLessThan(160);
 expect(run.relieved).toHaveLength(run.runs.length);
 expect(run.lines.some(line=>line.includes("retired nothing")&&line.includes("nichts ausgemustert"))).toBe(true);
 expect(run.schedule.progress()).toMatchObject({futilePasses:run.runs.length,waitMilliseconds:600_000,lastRemoved:0});
});

test("the backoff ends when the pressure ends, so a later pressure starts at the cooldown again",async()=>{
 const run=futileRun();
 await run.schedule.tick();await run.schedule.settle();run.advance(121_000);await run.schedule.tick();await run.schedule.settle();
 expect(run.schedule.progress().futilePasses).toBe(2);
 run.facts(calm);run.advance(15_000);await run.schedule.tick();await run.schedule.settle();
 expect(run.schedule.progress().futilePasses).toBe(0);
 run.facts(pressed);run.advance(61_000);expect(await run.schedule.tick()).toBe("high-watermark");await run.schedule.settle();
 expect(run.schedule.progress()).toMatchObject({futilePasses:1,waitMilliseconds:120_000});
});

test("a pass that relieves the store (retires entries) resets the futile count and a failing relief is told, never thrown",async()=>{
 let at=10_000_000,removed=0;const lines:string[]=[],schedule=createUnitRetirementScheduleV1({root:root(),workspace:"/workspace",say:line=>lines.push(line),now:()=>at,facts:async()=>pressed,lastRunMs:0,retire:async()=>removed,relieve:async()=>{throw Error("busy");}});
 await schedule.tick();await schedule.settle();expect(schedule.progress().futilePasses).toBe(1);
 expect(lines.some(line=>line.includes("cache store relief failed: busy")&&line.includes("Entlastung des Cache-Speichers fehlgeschlagen: busy"))).toBe(true);
 at+=130_000;removed=3;await schedule.tick();await schedule.settle();expect(schedule.progress()).toMatchObject({futilePasses:0,lastRemoved:3});
});

const lcg=(seed:number)=>()=>(seed=seed*48271%2147483647);
test("at 500 000 units the bound keeps the least recently used beyond the maximum and the oldest beyond the age, equal to a python rendering, and its heap stays flat over repeated passes",()=>{
 const next=lcg(7),count=500_000,now=2_000_000_000,rows=Array.from({length:count},(_,index)=>({key:`u${index}`,accessed:now-next()%(90*86_400_000)})),maximum=400_000,age=15*86_400_000;
 const heap=():number=>{Bun.gc(true);return (require("bun:jsc") as {heapSize():number}).heapSize();};
 const result=boundedUnitsV1(rows,now,maximum,age);heap();const before=heap();
 for(let pass=0;pass<5;pass++)boundedUnitsV1(rows,now,maximum,age);
 expect(heap()-before).toBeLessThan(64*1024*1024);
 const python=spawnSync("python3",["-I","-c",`import sys,json
seed=7;count=${count};now=${now};rows=[]
for i in range(count):
    seed=seed*48271%2147483647
    rows.append(("u%d"%i,now-seed%(90*86400000)))
rows.sort(key=lambda r:(r[1],r[0]))
aged=[r for r in rows if now-r[1]>${age}];kept=rows[len(aged):]
surplus=kept[:max(0,len(kept)-${maximum})]
print(json.dumps([len(aged),len(surplus),aged[0][0],surplus[0][0] if surplus else None,surplus[-1][0] if surplus else None]))`],{encoding:"utf8",maxBuffer:1<<20});
 if(python.status!==0)throw Error(String(python.stderr));const expected=JSON.parse(python.stdout) as [number,number,string,string|null,string|null];
 expect([result.aged.length,result.surplus.length,result.aged[0]!.key,result.surplus[0]?.key??null,result.surplus.at(-1)?.key??null]).toEqual(expected);
 expect(result.aged.length+result.surplus.length).toBeGreaterThan(0);
},120_000);

test("only a store that serves the fleet and whose cap lies below the need of its role shortens the life of unused units, and the pass is told so",async()=>{
 expect(squeezedUnusedMillisecondsV1({capBytes:59*G,roleFloorBytes:60*G})).toBe(12*3_600_000);
 expect(squeezedUnusedMillisecondsV1({capBytes:60*G,roleFloorBytes:60*G})).toBeUndefined();
 expect(squeezedUnusedMillisecondsV1({capBytes:1*G}),"a worker serves nobody: its units keep the periods of the policy").toBeUndefined();
 for(const [roleFloorBytes,expected] of [[101*G,43_200_000],[100*G,undefined]] as const){
  const told:(number|undefined)[]=[],schedule=createUnitRetirementScheduleV1({root:root(),workspace:"/workspace",say:()=>{},now:()=>1_000_000,facts:async()=>({...calm,roleFloorBytes}),retire:async(_root,_nowMs,_signal,options)=>{told.push(options.unusedMilliseconds);return 0;}});
  await schedule.tick();await schedule.settle();expect(told).toEqual([expected]);
 }
});

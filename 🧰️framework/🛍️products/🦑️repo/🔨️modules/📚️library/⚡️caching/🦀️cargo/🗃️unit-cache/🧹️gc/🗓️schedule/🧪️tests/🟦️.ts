import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createUnitRetirementScheduleV1,type UnitRetirementFactsV1} from "../🟦️.ts";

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

/** 🪩️ Contract: a wait for a task under a budget answers as the Python model does, a task that has settled answers at once, and ten thousand waiters that gave up leave no reaction on a task that stays pending (`Promise.race` leaves one each: the control proves the count detects it).
 * @see ./🐍️.py */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {casSettledWithinV1} from "../🟦️.ts";

const sleep=(milliseconds:number)=>new Promise<void>(done=>{setTimeout(done,milliseconds);});

test.skipIf(!Bun.which("python3"))("the answer equals the Python model on a table of tasks and budgets",async()=>{
 const cases=[{settleAt:10,budgetAt:120},{settleAt:null,budgetAt:30},{settleAt:90,budgetAt:30},{settleAt:0,budgetAt:40},{settleAt:20,budgetAt:200},{settleAt:null,budgetAt:60}];
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify({cases}),encoding:"utf8"});expect(run.status).toBe(0);
 const expected=(JSON.parse(run.stdout) as {answers:boolean[]}).answers;
 const answers=await Promise.all(cases.map(async row=>{const task=row.settleAt===null?new Promise<void>(()=>undefined):sleep(row.settleAt);return casSettledWithinV1(task,sleep(row.budgetAt));}));
 expect(answers).toEqual(expected);
});

test("a task that has settled answers at once, for every later waiter too",async()=>{
 const task=Promise.resolve();await task;
 expect(await casSettledWithinV1(task,sleep(1000))).toBe(true);expect(await casSettledWithinV1(task,sleep(1000))).toBe(true);
 const failed=Promise.reject(new Error("x"));failed.catch(()=>undefined);expect(await casSettledWithinV1(failed,sleep(1000))).toBe(true);
});

test("ten thousand waiters that gave up leave no promise behind on a task that stays pending, where Promise.race keeps ten thousand",async()=>{
 const jsc=await import("bun:jsc") as {heapStats():{objectTypeCounts:Record<string,number>}};
 const live=():number=>{Bun.gc(true);return jsc.heapStats().objectTypeCounts.Promise??0;};
 const hold=new Promise<void>(()=>undefined),before=live();
 await Promise.all(Array.from({length:10000},()=>casSettledWithinV1(hold,sleep(1))));
 const afterOurs=live();
 const control=new Promise<void>(()=>undefined);
 await Promise.all(Array.from({length:10000},()=>Promise.race([control,sleep(1)])));
 const afterRace=live();
 expect(afterOurs-before).toBeLessThan(500);
 expect(afterRace-afterOurs).toBeGreaterThan(5000);
},60000);

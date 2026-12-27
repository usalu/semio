import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import {responsiveBudgetStepV1,runBoundedOffloadPhaseV1} from "../🟦️.ts";

const spentAfter=(elapsed:readonly number[]):number|null=>{
 let state={creditMilliseconds:0,wallMilliseconds:0};
 for(const [at,value] of elapsed.entries()){const next=responsiveBudgetStepV1(state,value,{limitMilliseconds:fixture.limit,stepMilliseconds:fixture.step,wallMilliseconds:fixture.wall});if(next.spent)return at+1;state=next;}
 return null;
};

test("a responsive budget is spent like the fixture and the Python model say",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const expected=fixture.cases.map(row=>row.spentAfter);
 expect(fixture.cases.map(row=>spentAfter(row.elapsed))).toEqual(expected);
 expect(JSON.parse(run.stdout)).toEqual(expected);
});

const reads=async():Promise<string>=>{for(let at=0;at<5;at++)await new Promise(done=>setTimeout(done,5));return "read";};
const block=(milliseconds:number):void=>{setTimeout(()=>{const until=performance.now()+milliseconds;while(performance.now()<until);},1);};
const never=new AbortController().signal;

test("a read starved by the process's own synchronous work is not given up, one that never answers is",async()=>{
 block(400);
 expect(await runBoundedOffloadPhaseV1(reads,{cancelled:never,milliseconds:200})).toEqual({kind:"timeout"});
 block(400);
 expect(await runBoundedOffloadPhaseV1(reads,{cancelled:never,milliseconds:200,responsive:{stepMilliseconds:20,wallMilliseconds:5000}})).toEqual({kind:"done",value:"read"});
 expect(await runBoundedOffloadPhaseV1(()=>new Promise<never>(()=>{}),{cancelled:never,milliseconds:100,responsive:{stepMilliseconds:20,wallMilliseconds:5000}})).toEqual({kind:"timeout"});
});

test("a budget that is no number is refused",async()=>{
 await expect(runBoundedOffloadPhaseV1(reads,{cancelled:never,milliseconds:Number.NaN})).rejects.toThrow("not a number");
});

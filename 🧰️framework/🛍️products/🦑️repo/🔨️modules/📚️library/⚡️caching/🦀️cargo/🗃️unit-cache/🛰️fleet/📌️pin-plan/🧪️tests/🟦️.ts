import {expect,test} from "bun:test";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {planSpoolPinV1} from "../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

/** 📌️ Contract of the spool pin: it holds exactly the objects of the live units inside the schema bounds (jobs, bytes, age), and releases everything else so the host store can collect it; fixed by the vectors beside this file and recomputed by the Python oracle. */
const python=testPythonV1(),oracle=(request:unknown):any=>{
 const run=Bun.spawnSync([python!,"-I",join(import.meta.dir,"🐍️.py")],{stdin:new TextEncoder().encode(JSON.stringify(request)),stdout:"pipe",stderr:"pipe"});
 expect(run.exitCode,run.stderr.toString()).toBe(0);return JSON.parse(run.stdout.toString());
};

test("the vectors fix what a spool pin holds and the Python oracle computes the same",()=>{
 const actual=vectors.cases.map(row=>planSpoolPinV1(row.jobs,row.bounds,row.now));
 expect(actual).toEqual(vectors.cases.map(row=>row.expected));
 expect(oracle({cases:vectors.cases})).toEqual(actual);
});

test("generated spools: the plan equals the oracle and never exceeds a bound",()=>{
 let seed=7;const next=(limit:number)=>{seed=(seed*1103515245+12345)%2147483648;return seed%limit;};
 const cases=Array.from({length:50},()=>({bounds:{maximumJobs:1+next(8),maximumBytes:next(200),maximumAgeMilliseconds:1000},now:5000,jobs:Array.from({length:next(12)},(_,index)=>({name:String(next(40)).padStart(2,"0")+"-"+index,queuedMs:3500+next(1600),objects:Array.from({length:next(4)},()=>{const id=next(10);return {sha256:"o"+id,bytes:10+id*3};})}))}));
 const actual=cases.map(row=>planSpoolPinV1(row.jobs,row.bounds,row.now));
 expect(oracle({cases})).toEqual(actual);
 actual.forEach((plan,index)=>{expect(plan.names.length).toBeLessThanOrEqual(cases[index].bounds.maximumJobs);expect(plan.bytes).toBeLessThanOrEqual(cases[index].bounds.maximumBytes);});
});

test("the schema bounds the pin by jobs and by bytes below the store cap",()=>{
 expect(schema.definitions.Policy.const.uploader.pinMaximumBytes).toBeGreaterThan(0);
 expect(schema.definitions.Policy.const.uploader.pinMaximumBytes).toBeLessThan(45*1024**3/2);
});

import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {CAS_SWEEP_STEP_V1,casNextSweepStepV1,type CasSweepOutcomeV1} from "../🟦️.ts";

const path=join(import.meta.dir,"🧫️fixtures","🔣️.json"),fixture=JSON.parse(readFileSync(path,"utf8")) as {policy:typeof CAS_SWEEP_STEP_V1;next:{name:string;step:number;base:number;outcome:{freed:number;complete:boolean}|null}[];walk:{name:string;start:number;base:number;garbage:number[]}[]};
const run=spawnSync(testPythonV1()??"python3",["-I",join(import.meta.dir,"🐍️.py"),path],{encoding:"utf8"}),oracle=JSON.parse(run.stdout) as {next:number[];walk:number[][]};
const outcome=(row:{outcome:{freed:number;complete:boolean}|null}):CasSweepOutcomeV1=>row.outcome===null?undefined:{freedBytes:row.outcome.freed,complete:row.outcome.complete};

test("the declared sweep step policy of the schema is the fixture policy",()=>{expect(JSON.parse(JSON.stringify(CAS_SWEEP_STEP_V1))).toEqual(fixture.policy);});

test("the independent oracle ran and answered every vector",()=>{expect(run.status).toBe(0);expect(oracle.next.length).toBe(fixture.next.length);expect(oracle.walk.length).toBe(fixture.walk.length);});

test("the next step of every vector equals the independent oracle",()=>{
 fixture.next.forEach((row,index)=>expect(casNextSweepStepV1(row.step,outcome(row),row.base),row.name).toBe(oracle.next[index]!));
});

test("a walk of sweeps follows the garbage: it grows to the ceiling under intake and returns to the base when calm",()=>{
 fixture.walk.forEach((row,index)=>{
  let step=row.start;const steps=row.garbage.map(garbage=>step=casNextSweepStepV1(step,{freedBytes:Math.min(step,garbage),complete:true},row.base));
  expect(steps,row.name).toEqual(oracle.walk[index]!);
 });
 const intake=fixture.walk[0]!;let step=intake.start;
 for(const garbage of intake.garbage)step=casNextSweepStepV1(step,{freedBytes:Math.min(step,garbage),complete:true},intake.base);
 expect(step).toBeGreaterThanOrEqual(intake.garbage[0]!);
});

test("a failed, refused or partial sweep never changes the step",()=>{
 expect(casNextSweepStepV1(8*2**30,undefined,4*2**30)).toBe(8*2**30);
 expect(casNextSweepStepV1(8*2**30,{freedBytes:8*2**30,complete:false},4*2**30)).toBe(8*2**30);
});

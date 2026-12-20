/** 🔁️ Contract: a native Cargo artifact build that failed only on units that waited too long for compiler admission runs again while every run finishes units and stops after the stalled runs of the schema; its root cause is the typed evidence, also behind a later refusal of the closed owner; any other failure and a cancellation never run again.
 * @see ../../🔁️tempfail/🟦️.ts */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {getEventListeners} from "node:events";
import backoff from "./🔣️.json" with {type:"json"};
import Ajv from "ajv";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {refuseNativeBuildV1} from "../../../📖️texts/🟦️.ts";
import {AdmissionTempfailErrorV1,TempfailFactsV1,ADMISSION_BOUNDS_V1,cargoAdmissionTempfailEvidenceV1,cargoArtifactBuildFailureLinesV1,isArtifactCompilerTempfailV1,retryArtifactCompilerTempfailV1} from "../../🔁️tempfail/🟦️.ts";

const tag=ADMISSION_BOUNDS_V1.tempfailTag,waited=`semio-build-scheduler: ${tag}waited 120 s in the compiler queue while Cargo holds its unit locks`;
const failed=(reason:string,tempfail=false)=>refuseNativeBuildV1("failed","native-build.cargo-artifact-build",{value:"failed",owner:"pack_typst_font_assets",value2:"\n"+reason},tempfail?{cause:cargoAdmissionTempfailEvidenceV1()}:undefined);
const ports=(extra:Record<string,unknown>={})=>({check:()=>{},report:()=>{},wait:async()=>{},...extra});

test("the reason lines are read from the data of the refusal, and the evidence validates against the schema", () => {
  expect(cargoArtifactBuildFailureLinesV1(failed(waited))).toEqual(["",waited]);
  expect(cargoArtifactBuildFailureLinesV1(Error(waited))).toBeUndefined();
  expect(new Ajv().validate(schema.definitions.CargoAdmissionTempfailEvidenceV1,cargoAdmissionTempfailEvidenceV1())).toBe(true);
  expect(new Ajv().validate(schema.definitions.CargoAdmissionTempfailEvidenceV1,{...cargoAdmissionTempfailEvidenceV1(),extra:1})).toBe(false);
  expect("tempfailStalledRuns" in ADMISSION_BOUNDS_V1).toBe(false);
});

test("only the typed evidence makes a failure a tempfail, never its message", () => {
  expect(isArtifactCompilerTempfailV1(failed(waited,true))).toBe(true);
  expect(isArtifactCompilerTempfailV1(failed(waited))).toBe(false);
  expect(isArtifactCompilerTempfailV1(Error(waited))).toBe(false);
});

test("the cascade of a closed owner is a tempfail by its root cause", () => {
  const first=failed(waited,true),cascade=new Error("Original process admission closed - first failure: "+first.message,{cause:first});
  expect(isArtifactCompilerTempfailV1(cascade)).toBe(true);
  expect(isArtifactCompilerTempfailV1(new Error("Original process admission closed",{cause:failed("error[E0425]: missing")}))).toBe(false);
});

test("a progressing run is run again beyond the old limit and succeeds", async () => {
  let runs=0,finished=0;const limit=Math.ceil(ADMISSION_BOUNDS_V1.queueMilliseconds/ADMISSION_BOUNDS_V1.tempfailMilliseconds),waits:number[]=[];
  const built=await retryArtifactCompilerTempfailV1(async()=>{finished+=3;if(++runs<=limit)throw failed(waited,true);return "built";},ports({progress:()=>finished,wait:async(ms:number)=>{waits.push(ms);}}));
  expect({built,runs}).toEqual({built:"built",runs:limit+1});
  expect(waits.every(ms=>ms===ADMISSION_BOUNDS_V1.tempfailPauseMilliseconds)).toBe(true);
});

test("a stalled run is run again without limit while it only waits, and every run is told in both languages", async () => {
  let runs=0;const failure=failed(waited,true),said:string[]=[],waits:number[]=[];
  const built=await retryArtifactCompilerTempfailV1(async()=>{if(++runs<=500)throw failure;return "built";},ports({progress:()=>0,report:(text:string)=>said.push(text),wait:async(ms:number)=>{waits.push(ms);}}));
  expect({built,runs,reports:said.length}).toEqual({built:"built",runs:501,reports:500});
  expect(said[0]).toContain(" / ");
  expect(Math.max(...waits)).toBe(ADMISSION_BOUNDS_V1.tempfailPauseMaximumMilliseconds);
});

test("a run that finishes a unit resets the pause", async () => {
  let runs=0,finished=0;const failure=failed(waited,true),steps=[1,0,0,1,0,0,0],waits:number[]=[];
  const built=await retryArtifactCompilerTempfailV1(async()=>{if(runs<steps.length){finished+=steps[runs++]!;throw failure;}return "built";},ports({progress:()=>finished,wait:async(ms:number)=>{waits.push(ms);}}));
  expect(built).toBe("built");
  expect(waits).toEqual([5000,5000,10000,5000,5000,10000,20000]);
});

test("a real compiler failure and a cancellation are never run again", async () => {
  let runs=0;const real=failed("error[E0425]: missing");
  await expect(retryArtifactCompilerTempfailV1(async()=>{runs++;throw real;},ports())).rejects.toBe(real);
  expect(runs).toBe(1);
  runs=0;const stop=Error("cancelled"),tempfail=failed(waited,true);
  await expect(retryArtifactCompilerTempfailV1(async()=>{runs++;throw tempfail;},ports({check:()=>{if(runs>0)throw stop;}}))).rejects.toBe(stop);
  expect(runs).toBe(1);
});

const memoryWait="[unit-cache] [admission-tempfail] NOT RUN (capacity, retry later): parent memory wait limit reached for semio_s_artifact_bim_model, not a compile error, after 126 s";
const facts=(lines:string[])=>{const row=new TempfailFactsV1();for(const line of lines)row.line(line);return row.only;};

test("a component pass whose only failure is a memory or admission wait is tempfail-only", () => {
  expect(facts([memoryWait,"error: could not compile `semio-s-artifact` (lib)","  process didn't exit successfully: `rustc` (exit status: 75)"])).toBe(true);
  expect(facts([])).toBe(false);
  expect(facts([memoryWait,"error[E0425]: missing"])).toBe(false);
  expect(facts([memoryWait,"error: linking with `cc` failed"])).toBe(false);
  expect(facts([memoryWait,"  process didn't exit successfully: `rustc` (exit status: 1)"])).toBe(false);
});

test("a tempfail component pass error is a tempfail by its typed evidence and is run again until it succeeds", async () => {
  const error=new AdmissionTempfailErrorV1("Native build failed: pass");
  expect(isArtifactCompilerTempfailV1(error)).toBe(true);
  expect(isArtifactCompilerTempfailV1(Error("Native build failed: pass"))).toBe(false);
  let runs=0;
  expect(await retryArtifactCompilerTempfailV1(async()=>{if(++runs<=40)throw error;return "built";},ports({progress:()=>0}))).toBe("built");
  expect(runs).toBe(41);
});

test("the progress of a run is the units Cargo started that no admission refused", () => {
  const row=new TempfailFactsV1();
  for(const line of ["   Compiling cfg-if v1.0.5","   Compiling kurbo v0.13.1","   Compiling semio-framework-x v0.1.0",memoryWait.replace("semio_s_artifact_bim_model","kurbo"),"semio-build-scheduler: semio_framework_x (host): compiler broker refused admission: [admission-tempfail] waited 120 s"])row.line(line);
  expect(row.finished).toBe(1);expect(row.only).toBe(true);
});

test("retry backoff releases its only abort listener when elapsed or cancelled",async()=>{
  const sqlite=new Database(":memory:");
  try{
    const rows=sqlite.query("SELECT CASE WHEN json_extract(value, '$.active') AND NOT json_extract(value, '$.settled') THEN 1 ELSE 0 END AS listeners FROM json_each(?)").all(JSON.stringify(backoff));
    expect(rows).toEqual(backoff.map(({listeners})=>({listeners})));
  }finally{sqlite.close();}
  const actual:number[]=[];
  for(const outcome of ["elapsed","aborted","already-aborted"]){
    const controller=new AbortController(),stop=Error("cancelled"),failure=failed(waited,true);
    const count=()=>getEventListeners(controller.signal,"abort").length;
    let runs=0;
    const retry=retryArtifactCompilerTempfailV1(async()=>{
      if(++runs===1)throw failure;
      return "built";
    },{
      signal:controller.signal,
      check:()=>{if(controller.signal.aborted)throw stop;},
      report:()=>{
        if(outcome==="already-aborted"){controller.abort();return;}
        queueMicrotask(()=>{
          actual.push(count());
          if(outcome==="aborted")controller.abort();
        });
      },
    });
    if(outcome==="elapsed")expect(await retry).toBe("built");
    else await expect(retry).rejects.toBe(stop);
    actual.push(count());
  }
  expect(actual).toEqual(backoff.map(({listeners})=>listeners));
},13000);

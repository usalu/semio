/** 🔁️ Contract: a native Cargo artifact build that failed only on units that waited too long for compiler admission runs again while every run finishes units and stops after the stalled runs of the schema; its root cause is the typed evidence, also behind a later refusal of the closed owner; any other failure and a cancellation never run again.
 * @see ../../🔁️tempfail/🟦️.ts */
import {expect,test} from "bun:test";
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
  expect(ADMISSION_BOUNDS_V1.tempfailStalledRuns).toBeGreaterThanOrEqual(1);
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

test("a stalled run stops after the runs of the schema with the last error", async () => {
  let runs=0;const failure=failed(waited,true),said:string[]=[];
  await expect(retryArtifactCompilerTempfailV1(async()=>{runs++;throw failure;},ports({progress:()=>0,report:(text:string)=>said.push(text)}))).rejects.toBe(failure);
  expect({runs,reports:said.length}).toEqual({runs:ADMISSION_BOUNDS_V1.tempfailStalledRuns,reports:ADMISSION_BOUNDS_V1.tempfailStalledRuns-1});
  expect(said[0]).toContain(" / ");
});

test("a run that finishes a unit resets the stalled count", async () => {
  let runs=0,finished=0;const failure=failed(waited,true),steps=[1,0,0,1,0,0,0];
  await expect(retryArtifactCompilerTempfailV1(async()=>{finished+=steps[runs++]!;throw failure;},ports({progress:()=>finished}))).rejects.toBe(failure);
  expect(runs).toBe(steps.length);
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

test("a tempfail component pass error is a tempfail by its typed evidence, is run again while units finish and stops when none do", async () => {
  const error=new AdmissionTempfailErrorV1("Native build failed: pass");
  expect(isArtifactCompilerTempfailV1(error)).toBe(true);
  expect(isArtifactCompilerTempfailV1(Error("Native build failed: pass"))).toBe(false);
  let runs=0,finished=0;
  expect(await retryArtifactCompilerTempfailV1(async()=>{finished++;if(++runs<=ADMISSION_BOUNDS_V1.tempfailStalledRuns*3)throw error;return "built";},ports({progress:()=>finished}))).toBe("built");
  runs=0;
  await expect(retryArtifactCompilerTempfailV1(async()=>{runs++;throw error;},ports({progress:()=>0}))).rejects.toBe(error);
  expect(runs).toBe(ADMISSION_BOUNDS_V1.tempfailStalledRuns);
});

test("the progress of a run is the units Cargo started that no admission refused", () => {
  const row=new TempfailFactsV1();
  for(const line of ["   Compiling cfg-if v1.0.5","   Compiling kurbo v0.13.1","   Compiling semio-framework-x v0.1.0",memoryWait.replace("semio_s_artifact_bim_model","kurbo"),"semio-build-scheduler: semio_framework_x (host): compiler broker refused admission: [admission-tempfail] waited 120 s"])row.line(line);
  expect(row.finished).toBe(1);expect(row.only).toBe(true);
});

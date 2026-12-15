import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import rows from "./🔣️.json";
import { isArtifactCompilerFullV1, retryArtifactCompilerFullV1, retryProducedArtifactV1 } from "../../💽️recovery/🟦️.ts";
import { RepoErrorV1, renderRepoErrorV1 } from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/🚨️error/🟦️.ts";
import { refuseNativeBuildV1 } from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📖️texts/🟦️.ts";
import { ADMISSION_BOUNDS_V1, cargoAdmissionTempfailEvidenceV1, isArtifactCompilerTempfailV1, retryArtifactCompilerTempfailV1 } from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts";
import { cargoCompilerDiskFullEvidenceV1 } from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/💽️disk-full/🟦️.ts";
import { BoundedDiagnosticsV1, cargoArtifactDiskFullEvidenceV1 } from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🟦️.ts";
import evidenceSchema from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json" with {type:"json"};
import Ajv from "ajv";

const fullFailure=()=>new RepoErrorV1("failed","native-build.native-build.cargo-artifact-build",{},{cause:cargoCompilerDiskFullEvidenceV1()});
test("only a typed compiler disk-full build reopens the producer once", async () => {
 const db = new Database(":memory:");
 try { for (const row of rows) {
  let runs=0, recoveries=0, checks=0;
  const diagnostics=new BoundedDiagnosticsV1(null,()=>{});for(const line of row.lines)diagnostics.line(line);
  const cause=cargoArtifactDiskFullEvidenceV1(diagnostics,row.cancelled,row.launchFailed),error=new RepoErrorV1("failed","native-build.native-build.cargo-artifact-build",{},cause?{cause}:undefined);
  if(cause)expect(new Ajv().validate(evidenceSchema.definitions.CargoCompilerDiskFullEvidenceV1,cause)).toBe(true);
  const run=async()=>{if(++runs===1)throw error;return "built";};
  const promise=retryArtifactCompilerFullV1(run,{check:()=>{checks++;},recover:async()=>{recoveries++;}});
  if(row.retry)expect(await promise).toBe("built");else await expect(promise).rejects.toBe(error);
  const oracle=db.query("SELECT CASE WHEN ?1 THEN 2 ELSE 1 END AS runs, CASE WHEN ?1 THEN 1 ELSE 0 END AS recoveries").get(row.retry?1:0) as {runs:number;recoveries:number};
  expect({runs,recoveries}).toEqual(oracle);expect(checks).toBe(row.retry?2:0);expect(isArtifactCompilerFullV1(error)).toBe(row.retry);
 }} finally {db.close();}
});
test("the same words in the message, a plain error or foreign evidence never reopen the producer",async()=>{
 for(const error of [Error("Cargo artifact build failed: owner\nNo space left on device"),Error("No space left on device"),new RepoErrorV1("failed","native-build.native-build.cargo-artifact-build",{value2:"No space left on device"}),new RepoErrorV1("failed","native-build.native-build.cargo-artifact-build",{},{cause:cargoAdmissionTempfailEvidenceV1()}),new RepoErrorV1("failed","native-build.other",{},{cause:cargoCompilerDiskFullEvidenceV1()}),new RepoErrorV1("failed","native-build.native-build.cargo-artifact-build",{},{cause:{version:1,kind:"cargo-compiler-disk-full",extra:true}})]){
  let runs=0;await expect(retryArtifactCompilerFullV1(async()=>{runs++;throw error;},{check:()=>{},recover:async()=>{}})).rejects.toBe(error);expect(runs).toBe(1);expect(isArtifactCompilerFullV1(error)).toBe(false);
 }
});
test("a second disk full is returned and cancellation prevents reopening",async()=>{
 let runs=0;const failure=fullFailure();
 await expect(retryArtifactCompilerFullV1(async()=>{runs++;throw failure;},{check:()=>{},recover:async()=>{}})).rejects.toBe(failure);expect(runs).toBe(2);
 const cancelled=Error("cancelled");runs=0;await expect(retryArtifactCompilerFullV1(async()=>{runs++;throw failure;},{check:()=>{throw cancelled;},recover:async()=>{}})).rejects.toBe(cancelled);expect(runs).toBe(1);
});

const tempfailFailure=()=>new RepoErrorV1("failed","native-build.native-build.cargo-artifact-build",{},{cause:cargoAdmissionTempfailEvidenceV1()});
test("a typed tempfail build is run again once after the first pause of the admission schema and reports in both languages", async () => {
 let runs=0;const waits:number[]=[],said:string[]=[];
 expect(await retryArtifactCompilerTempfailV1(async()=>{if(++runs===1)throw tempfailFailure();return "built";},{check:()=>{},report:text=>said.push(text),wait:async ms=>{waits.push(ms);}})).toBe("built");
 expect({runs,waits,reports:said.length}).toEqual({runs:2,waits:[ADMISSION_BOUNDS_V1.tempfailPauseMilliseconds],reports:1});expect(said[0]).toContain(" / ");
});
test("the same words in the message of another error never run again", async () => {
 const lookalike=Error("Cargo artifact build failed: owner\n[admission-tempfail] waited 120 s in the compiler queue");let runs=0;
 await expect(retryArtifactCompilerTempfailV1(async()=>{runs++;throw lookalike;},{check:()=>{},report:()=>{},wait:async()=>{}})).rejects.toBe(lookalike);expect(runs).toBe(1);
});
test("a build that waits too long again and again but finishes units each run is run until it succeeds", async () => {
 let runs=0,finished=0;const waits:number[]=[];
 const built=await retryArtifactCompilerTempfailV1(async()=>{finished+=5;if(++runs<=ADMISSION_BOUNDS_V1.tempfailStalledRuns*4)throw tempfailFailure();return runs;},{check:()=>{},report:()=>{},wait:async ms=>{waits.push(ms);},progress:()=>finished});
 expect(built).toBe(ADMISSION_BOUNDS_V1.tempfailStalledRuns*4+1);expect(new Set(waits)).toEqual(new Set([ADMISSION_BOUNDS_V1.tempfailPauseMilliseconds]));
});
test("a build that finishes no unit stops after the stalled runs of the schema, and a run with progress resets the count", async () => {
 let runs=0,finished=0;const failure=tempfailFailure(),waits:number[]=[];
 await expect(retryArtifactCompilerTempfailV1(async()=>{runs++;throw failure;},{check:()=>{},report:()=>{},wait:async ms=>{waits.push(ms);},progress:()=>finished})).rejects.toBe(failure);
 expect(runs).toBe(ADMISSION_BOUNDS_V1.tempfailStalledRuns);expect(waits.length).toBe(runs-1);
 runs=0;const steps=[1,0,0,1,0,0,0];
 await expect(retryArtifactCompilerTempfailV1(async()=>{finished+=steps[runs++]!;throw failure;},{check:()=>{},report:()=>{},wait:async()=>{},progress:()=>finished})).rejects.toBe(failure);
 expect(runs).toBe(steps.length);
});
test("the later refusal of a closed owner is judged by the tempfail it repeats, and a closed owner after a real failure is not", async () => {
 const first=tempfailFailure(),cascade=new Error("Original process admission closed - first failure: tempfail",{cause:first}),real=Error("Cargo artifact build failed: owner\nerror[E0425]: no"),later=new Error("Original process admission closed - first failure: error[E0425]",{cause:real});
 let runs=0,finished=0;
 expect(await retryArtifactCompilerTempfailV1(async()=>{if(++runs===1)throw first;if(runs===2)throw cascade;return "built";},{check:()=>{},report:()=>{},wait:async()=>{},progress:()=>finished+=1})).toBe("built");
 expect(runs).toBe(3);runs=0;
 await expect(retryArtifactCompilerTempfailV1(async()=>{runs++;throw later;},{check:()=>{},report:()=>{},wait:async()=>{}})).rejects.toBe(later);
 expect(runs).toBe(1);
});
test("cancellation during the pause ends the retry with the cancellation, not with another run", async () => {
 let runs=0,stop=false;const cancelled=Error("cancelled");
 await expect(retryArtifactCompilerTempfailV1(async()=>{runs++;throw tempfailFailure();},{check:()=>{if(stop)throw cancelled;},report:()=>{},wait:async()=>{stop=true;}})).rejects.toBe(cancelled);
 expect(runs).toBe(1);
 const controller=new AbortController();runs=0;
 await expect(retryArtifactCompilerTempfailV1(async()=>{runs++;controller.abort();throw tempfailFailure();},{check:()=>{if(controller.signal.aborted)throw cancelled;},signal:controller.signal,report:()=>{}})).rejects.toBe(cancelled);
 expect(runs).toBe(1);
});
test("the default pause ends early on abort and the retry rethrows the abort", async () => {
 const stopped=new AbortController(),reason=Error("stopped");let runs=0;
 await expect(retryArtifactCompilerTempfailV1(async()=>{runs++;setTimeout(()=>stopped.abort(reason),10);throw tempfailFailure();},{check:()=>{stopped.signal.throwIfAborted();},signal:stopped.signal,report:()=>{}})).rejects.toBe(reason);expect(runs).toBe(1);
});
test("a real error after a tempfail is not run again", async () => {
 let runs=0;const failure=tempfailFailure(),real=Error("Cargo artifact build failed: owner\nerror[E0425]: no");
 await expect(retryArtifactCompilerTempfailV1(async()=>{if(++runs===1)throw failure;throw real;},{check:()=>{},report:()=>{},wait:async()=>{}})).rejects.toBe(real);
 expect(runs).toBe(2);
});

test("a production that waited too long for admission runs again, an inspection never does", async () => {
 let runs=0;const said:string[]=[],waits:number[]=[];
 const ports={check:()=>{},report:(text:string)=>said.push(text),wait:async(ms:number)=>{waits.push(ms);}};
 expect(await retryProducedArtifactV1("produce",async()=>{if(++runs===1)throw tempfailFailure();return "built";},ports)).toBe("built");
 expect({runs,reports:said.length,waits}).toEqual({runs:2,reports:1,waits:[ADMISSION_BOUNDS_V1.tempfailPauseMilliseconds]});
 runs=0;const failure=tempfailFailure();
 await expect(retryProducedArtifactV1("inspect",async()=>{runs++;throw failure;},ports)).rejects.toBe(failure);
 expect(runs).toBe(1);
});
const componentTempfailFailure=()=>refuseNativeBuildV1("failed","component-pass.native-build-failed-only-on-compiler-admission-tempfail",{value:"semio-hub-stdio-pdf-component (prototype-00-lean)",value2:"report.md",value3:""},{cause:cargoAdmissionTempfailEvidenceV1()});
test("a typed component pass tempfail refusal is recognized by its cause only and its message keeps the build failure", () => {
 const failure=componentTempfailFailure();
 expect(isArtifactCompilerTempfailV1(failure)).toBe(true);
 for(const[language,text]of[["en","Native build failed: semio-hub-stdio-pdf-component (prototype-00-lean); report report.md"],["de","Native-Build fehlgeschlagen: semio-hub-stdio-pdf-component (prototype-00-lean); Bericht report.md"]])expect(renderRepoErrorV1(failure,language)).toBe(text);
 expect(isArtifactCompilerTempfailV1(Error("Native build failed: [admission-tempfail]"))).toBe(false);
 expect(isArtifactCompilerTempfailV1(refuseNativeBuildV1("failed","component-pass.native-build-failed-only-on-compiler-admission-tempfail",{value:"a",value2:"b",value3:""}))).toBe(false);
});
test("a component pass tempfail runs the build again like any tempfail and keeps a real compile error fatal at once", async () => {
 let runs=0,finished=0;const waits:number[]=[];
 expect(await retryArtifactCompilerTempfailV1(async()=>{if(++runs<3)throw componentTempfailFailure();return "linked";},{check:()=>{},report:()=>{},wait:async ms=>{waits.push(ms);},progress:()=>finished+=1})).toBe("linked");
 expect({runs,waits}).toEqual({runs:3,waits:[ADMISSION_BOUNDS_V1.tempfailPauseMilliseconds,ADMISSION_BOUNDS_V1.tempfailPauseMilliseconds]});
 const hard=Error("error[E0599]: no method");runs=0;
 await expect(retryArtifactCompilerTempfailV1(async()=>{runs++;throw hard;},{check:()=>{},report:()=>{},wait:async()=>{}})).rejects.toBe(hard);expect(runs).toBe(1);
});

import {resolve} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {isRepoErrorV1} from "../../../../🏗️build/🗣️language/🚨️error/🟦️.ts";
import {NATIVE_BUILD_TEXTS_V1} from "../../📖️texts/🟦️.ts";

/** 🔎️ What one output line of Cargo says about the failure: `true` a wrapper that ended `EX_TEMPFAIL` after waiting for admission (it carries `bounds.tempfailTag`), `false` any other failed unit, `undefined` nothing. The one rule behind the failure reason of a native build, the reruns of `repo cargo` and the unit retry; the twin of `failure_line` of the native session.
 * @see ../🧪️tests/⌛️deadlines/tempfail.json */
export function failureLineV1(text:string):boolean|undefined{
 const bounds=schema.definitions.Policy.const.bounds;
 if(text.includes(bounds.parentMemoryFinalTag.trimEnd()))return false;
 if(text.includes(bounds.tempfailTag.trimEnd())||text.includes(bounds.parentMemoryTag.trimEnd()))return true;
 return(text.includes("process didn't exit successfully")&&!text.includes("(exit status: 75)"))||text.startsWith("error[")||(text.startsWith("error: could not compile")&&text.includes("previous error"))?false:undefined;
}

/** ⏱️ The bounds of the compiler admission: how long a wrapper waits while its Cargo holds unit locks (`tempfailMilliseconds`), the mark it leaves (`tempfailTag`), the pauses between the runs of `repo cargo` and the budget of all of them (`queueMilliseconds`).
 * @see ../🧬️schema/🔣️.json */
export const ADMISSION_BOUNDS_V1=schema.definitions.Policy.const.bounds;

/** 🔐️ Whether another build can wait for the unit locks of the build with this environment: every build but one whose build directory is the pooled lane it claimed (`Policy.unitLocks`).
 * @see ../🧪️tests/🔐️unit-locks/🔣️.json */
export function unitLocksSharedV1(environment:Readonly<Record<string,string|undefined>>):boolean{
 const names=schema.definitions.Policy.const.unitLocks,root=environment[names.cacheRootEnvironment],lane=environment[names.laneEnvironment],build=environment[names.buildDirectoryEnvironment];
 return!(root&&lane&&build&&resolve(build)===resolve(root,names.lanesDirectory,lane));
}

/** 🧾️ Summarizes one Cargo attempt for retry without retaining its output. */
export class TempfailOutputV1{
 private waited=false;
 private failed=false;
 line(text:string):void{
  const verdict=failureLineV1(text);
  if(verdict===true)this.waited=true;
  if(verdict===false)this.failed=true;
 }
 get onlyTempfail():boolean{return this.waited&&!this.failed;}
}

/** 🧮️ Whether a failed run ended only on units that waited too long: at least one such unit and no other failure. */
export function onlyTempfailV1(lines:readonly string[]):boolean{
 const output=new TempfailOutputV1();
 for(const line of lines)output.line(line);
 return output.onlyTempfail;
}

/** ⏳️ The pause before run `round` (1 based) after a run that failed only on waiting units: doubles from `tempfailPauseMilliseconds` up to `tempfailPauseMaximumMilliseconds`. */
export function tempfailPauseV1(round:number):number{
 return Math.min(ADMISSION_BOUNDS_V1.tempfailPauseMilliseconds*2**Math.min(Math.max(round-1,0),16),ADMISSION_BOUNDS_V1.tempfailPauseMaximumMilliseconds);
}

/** 🔁️ Runs a build, and again after a pause (told in both languages) while it failed only on units that waited for admission or memory. The runs have no limit of count or time: a unit that waits for memory the host only does not have yet is never a failure of the build (the units that can never fit end in a final refusal, not in this tag); success, a failure of another kind and cancellation (130, never retried) end it.
 * @see ../🧪️tests/⌛️deadlines/tempfail.json */
export async function retryWhenTempfailV1<T extends Readonly<{status:number;onlyTempfail:boolean}>>(input:Readonly<{run:()=>Promise<T>;wait:(milliseconds:number)=>Promise<void>;cancelled:()=>boolean;report:(text:string)=>void}>):Promise<T|Readonly<{status:130}>>{
 let round=0;
 for(;;){
  const outcome=await input.run();round++;
  if(outcome.status===0||input.cancelled()||!outcome.onlyTempfail)return outcome;
  const pause=tempfailPauseV1(round);
  input.report(`units wait for compiler admission or memory and ended so that Cargo frees its unit locks; running the build again in ${Math.round(pause/1000)} s (run ${round}), no time limit, finished units are kept, cancel to stop / Einheiten warten auf Compiler-Zulassung oder Speicher und endeten, damit Cargo seine Einheiten-Sperren freigibt; der Build läuft in ${Math.round(pause/1000)} s erneut (Lauf ${round}), ohne Zeitgrenze, fertige Einheiten bleiben erhalten, zum Beenden abbrechen`);
  await input.wait(pause);if(input.cancelled())return{status:130};
 }
}

/** 🔎️ The lines of the reason of a failed Cargo artifact build refusal (`native-build.cargo-artifact-build` with value `failed`), read from its data and never from its machine message, whose line breaks are escaped; `undefined` for any other error.
 * @see ../📖️texts/🔣️.json */
export function cargoArtifactBuildFailureLinesV1(error:unknown):readonly string[]|undefined{
 if(!isRepoErrorV1(error)||error.key!==`${NATIVE_BUILD_TEXTS_V1.id}.native-build.cargo-artifact-build`||error.values.value!=="failed")return undefined;
 return String(error.values.value2??"").split("\n");
}

/** 🧾️ The typed cause of a failed Cargo artifact build that ended only on units that waited too long for compiler admission.
 * @see ../🧬️schema/🔣️.json */
export type CargoAdmissionTempfailEvidenceV1=Readonly<{version:1;kind:"cargo-admission-tempfail";status:101}>;

/** 🧾️ Builds the typed evidence that the failed Cargo run ended only on units that waited too long for compiler admission.
 * @see ../🧬️schema/🔣️.json */
export function cargoAdmissionTempfailEvidenceV1():CargoAdmissionTempfailEvidenceV1{
 const shape=schema.definitions.CargoAdmissionTempfailEvidenceV1.properties;
 return Object.freeze({version:shape.version.const as 1,kind:shape.kind.const as "cargo-admission-tempfail",status:shape.status.const as 101});
}

/** 🔎️ Recognizes the typed evidence by its exact shape (no other fields, the constants of the schema). */
export function isCargoAdmissionTempfailEvidenceV1(value:unknown):value is CargoAdmissionTempfailEvidenceV1{
 const row=value as Record<string,unknown>|null,expected=cargoAdmissionTempfailEvidenceV1() as Record<string,unknown>;
 return typeof value==="object"&&row!==null&&Object.keys(row).length===Object.keys(expected).length&&Object.keys(expected).every(name=>row[name]===expected[name]);
}

const unsettledFailures=new WeakSet<object>();

const TEMPFAIL_KEYS_V1:ReadonlySet<string>=new Set([`${NATIVE_BUILD_TEXTS_V1.id}.native-build.cargo-artifact-build`,`${NATIVE_BUILD_TEXTS_V1.id}.component-pass.native-build-failed-only-on-compiler-admission-tempfail`]);

/** 🔎️ Recognizes a failed Cargo artifact build by its root cause: the typed evidence (`isCargoAdmissionTempfailEvidenceV1`) on the `cause` of an `AdmissionTempfailErrorV1` or of a refusal with code `failed` and one of the keys `native-build.cargo-artifact-build`, `component-pass.native-build-failed-only-on-compiler-admission-tempfail`, found along the chain of causes, so the later refusal of a closed owner (`Original process admission closed - first failure: ...`, which carries the first failure as its cause) is judged by the failure it only repeats. Message text is never read.
 * @see ../🧬️schema/🔣️.json */
export function isArtifactCompilerTempfailV1(error:unknown):boolean{
 const seen=new Set<unknown>();
 for(let row=error;typeof row==="object"&&row!==null&&!seen.has(row)&&seen.size<32;row=(row as {cause?:unknown}).cause){
  seen.add(row);
  if(unsettledFailures.has(row))return false;
  if(isCargoAdmissionTempfailEvidenceV1((row as {cause?:unknown}).cause)&&(row instanceof AdmissionTempfailErrorV1||isRepoErrorV1(row)&&row.code==="failed"&&TEMPFAIL_KEYS_V1.has(row.key)))return true;
 }
 return false;
}

/** 🛑️ Preserves an escaped admission failure while preventing any outer retry of its already-failed issued operation. */
export function rejectUnsettledArtifactCompilerTempfailV1(error:unknown):never{if(isArtifactCompilerTempfailV1(error)&&typeof error==="object"&&error!==null)unsettledFailures.add(error);throw error;}

/** 🔁️ A failed Cargo pass that ended only on units that waited too long for compiler admission or memory (`[admission-tempfail]`): its `cause` is the typed evidence, so the run is entered again by the progress policy of `retryArtifactCompilerTempfailV1`; recognized through `isArtifactCompilerTempfailV1` like every other carrier of the evidence. */
export class AdmissionTempfailErrorV1 extends Error{
 readonly original?:unknown;
 constructor(message:string,original?:unknown){super(message,{cause:cargoAdmissionTempfailEvidenceV1()});this.name="AdmissionTempfailErrorV1";this.original=original;}
}

/** 🧮️ Collects the failure facts of the output lines of one Cargo run (`failureLineV1`, plus any plain compiler error line): `only` once a unit waited too long and nothing else failed. */
export class TempfailFactsV1{
 private waited=false;private other=false;private readonly compiling=new Set<string>();private readonly refused=new Set<string>();
 line(text:string):void{
  const plain=text.replace(/\x1b\[[0-9;]*m/gu,""),fact=failureLineV1(plain),started=/^\s*Compiling (\S+)/u.exec(plain)?.[1],unit=/limit reached for (\S+?),|^semio-build-scheduler: (\S+) \(/u.exec(plain);
  if(started)this.compiling.add(started.replaceAll("-","_"));
  if(fact===true&&unit)this.refused.add((unit[1]??unit[2]!).replaceAll("-","_"));
  if(fact===true)this.waited=true;
  else if(fact===false||/^error(?:\[[A-Z][A-Z0-9]*\])?:/u.test(plain)&&!plain.startsWith("error: could not compile"))this.other=true;
 }
 get only():boolean{return this.waited&&!this.other;}
 /** 📈️ The units Cargo started and no admission refused: the progress of a run whose output has no per-unit finish line (Cargo prints `Compiling` only for units that were not finished before). */
 get finished():number{let count=0;for(const name of this.compiling)if(!this.refused.has(name))count++;return count;}
}

const finishedUnits={count:0};

/** 📈️ Counts units a Cargo run finished (compiled, not replayed) in this process: the progress a rerun after a tempfail is measured by. */
export const recordFinishedUnitsV1=(count:number):void=>{finishedUnits.count+=Math.max(0,Math.floor(count));};

/** 📈️ The units finished so far in this process. */
export const finishedUnitsV1=():number=>finishedUnits.count;

/** 🔁️ Runs the whole production again, after the pause of the schema (bilingual report per run), while it failed only on units that waited for admission or memory. The runs have no limit: waiting for memory the host does not have yet is never a failure, every run is a complete production whose leases are released first and whose finished units Cargo keeps, so a run that finished nothing is still waiting in line (`progress` only fills the report); the units that can never fit are refused finally and are not this failure. Cancellation (`ports.check` throws) ends the pause, any other failure is rethrown.
 * @see ../🧪️tests/🔁️tempfail/🟦️.ts */
export async function retryArtifactCompilerTempfailV1<T>(run:()=>Promise<T>,ports:Readonly<{check():void;signal?:AbortSignal;report?:(text:string)=>void;wait?:(milliseconds:number)=>Promise<void>;progress?:()=>number}>):Promise<T>{
 const progress=ports.progress??finishedUnitsV1,report=ports.report??(text=>{process.stderr.write(text+"\n");});
 const signal=ports.signal;
 const wait=ports.wait??((milliseconds:number)=>new Promise<void>(resolve=>{
  if(signal?.aborted){resolve();return;}
  const finish=()=>{clearTimeout(timer);signal?.removeEventListener("abort",finish);resolve();};
  const timer=setTimeout(finish,milliseconds);
  signal?.addEventListener("abort",finish,{once:true});
 }));
 let seen=progress(),stalled=0,runs=0;
 for(;;){
  try{return await run();}catch(error){
   runs++;
   if(!isArtifactCompilerTempfailV1(error))throw error;
   ports.check();
   const now=progress();stalled=now>seen?0:stalled+1;seen=Math.max(seen,now);
   const pause=tempfailPauseV1(Math.max(stalled,1));
   report(`units wait for compiler admission or memory and ended so that Cargo frees its unit locks; running the build again in ${Math.round(pause/1000)} s (run ${runs}, ${stalled} without a new finished unit), no time limit, finished units are kept, cancel to stop / Einheiten warten auf Compiler-Zulassung oder Speicher und endeten, damit Cargo seine Einheiten-Sperren freigibt; der Build läuft in ${Math.round(pause/1000)} s erneut (Lauf ${runs}, ${stalled} ohne neue fertige Einheit), ohne Zeitgrenze, fertige Einheiten bleiben erhalten, zum Beenden abbrechen`);
   await wait(pause);ports.check();
  }
 }
}

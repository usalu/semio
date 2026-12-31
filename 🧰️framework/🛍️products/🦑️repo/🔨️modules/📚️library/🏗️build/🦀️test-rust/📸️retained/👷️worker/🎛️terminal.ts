import {createHash} from "node:crypto";
import {isAbsolute,relative,resolve,sep} from "node:path";
import type {OwnedCommandCaptureV1} from "../../../../../../../../🔨️modules/🏃️process/🎛️owned-execution/📥️capture/🟦️.ts";
import type {IssuedRetainedRustExecutablePlanV1} from "./🟦️.ts";
import type {RetainedRustHarnessOutcomeV1} from "../🧾️receipt/🟦️.ts";
import {boundedLinesV1} from "../../../../../../../../🔨️modules/🏃️process/📥️capture/📄️lines/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};

const libraryKinds=new Set(["lib","rlib","dylib","cdylib","staticlib","proc-macro"]);
const artifactOutputMaximum=schema.definitions.RetainedCargoOutput.const.maximumBytes;
const harnessOutputMaximum=1024*1024;
const digest=(text:string)=>createHash("sha256").update(text).digest("hex");

type CargoFrame=Readonly<{reason?:unknown;package_id?:unknown;profile?:{test?:unknown};target?:{name?:unknown;kind?:unknown;src_path?:unknown};executable?:unknown;success?:unknown}>;
/** 🔠️ Streams complete Cargo frames with a total byte limit and strict UTF-8 validation. */
export async function* retainedRustCargoFramesV1(output:AsyncIterable<Buffer>,maximumBytes:number=artifactOutputMaximum):AsyncGenerator<string>{
 if(!Number.isSafeInteger(maximumBytes)||maximumBytes<1||maximumBytes>artifactOutputMaximum)throw Error("Retained Cargo output bound required");
 async function* capped(){
  let bytes=0;
  for await(const chunk of output){
   bytes+=chunk.byteLength;
   if(bytes>maximumBytes)throw Error("Retained Cargo output exceeded its bound");
   yield chunk;
  }
 }
 yield* boundedLinesV1(capped(),{maximumLineBytes:maximumBytes,maximumLines:maximumBytes});
}

/** 🎯️ Requires the unique successful Cargo test artifact for the exact package, target and source. */
export class RetainedRustCargoArtifactV1{
 private executable?:string;
 private finished=false;
 private readonly plan:Pick<IssuedRetainedRustExecutablePlanV1,"packageId"|"target"|"source">;
 private readonly targetDirectory:string;
 constructor(plan:Pick<IssuedRetainedRustExecutablePlanV1,"packageId"|"target"|"source">,targetDirectory:string){
  if(!isAbsolute(targetDirectory))throw Error("Exact retained Cargo target directory required");
  this.plan=plan;
  this.targetDirectory=targetDirectory;
 }
 observe(value:unknown):void{
  if(!value||typeof value!=="object"||Array.isArray(value))return;
  const row=value as CargoFrame;
  if(row.reason==="build-finished"){
   if(this.finished||row.success!==true)throw Error("Exact Cargo build completion required");
   this.finished=true;
  }
  if(row.reason!=="compiler-artifact")return;
  if(this.finished)throw Error("Cargo artifact followed build completion");
  const target=row.target,plan=this.plan;
  if(!target||row.package_id!==plan.packageId||target.name!==plan.target.name||row.profile?.test!==true)return;
  const kind=target.kind;
  if(!Array.isArray(kind)||!kind.some(item=>plan.target.kind==="test"?item==="test":libraryKinds.has(item as string)))return;
  const source=target.src_path;
  if(typeof source!=="string"||!isAbsolute(source)||resolve(source)!==plan.source||typeof row.executable!=="string"||!isAbsolute(row.executable)||this.executable!==undefined)throw Error("Unique selected Cargo test executable required");
  this.executable=resolve(row.executable);
 }
 finish(status:number):string{
  if(status!==0)throw Error("Successful bounded retained Cargo build required");
  if(!this.finished||this.executable===undefined)throw Error("Completed selected Cargo test executable required");
  const local=relative(this.targetDirectory,this.executable);
  if(!local||isAbsolute(local)||local===".."||local.startsWith(".."+sep))throw Error("Cargo test artifact escaped its issued target directory");
  return this.executable;
 }
}

/** 📝️ Reads one exact observed libtest terminal from a successful or failed owned child. */
export function retainedRustLibtestOutcomeV1(capture:OwnedCommandCaptureV1,filter:string,executableDigest:string):RetainedRustHarnessOutcomeV1{
 if(capture.signal!==null||(capture.status!==0&&capture.status!==101)||Buffer.byteLength(capture.stdout)+Buffer.byteLength(capture.stderr)>harnessOutputMaximum||
  !/^[A-Za-z_][A-Za-z0-9_]*(?:::[A-Za-z_][A-Za-z0-9_]*)*(?![\s\S])/u.test(filter)||!/^[a-f0-9]{64}(?![\s\S])/u.test(executableDigest))throw Error("Complete bounded retained libtest terminal required");
 const passed=capture.status===0,expected=passed?"ok":"FAILED";
 let stage=0;
 for(const line of capture.stdout.split(/\r?\n/u)){
  if(/^running \d+ tests?$/u.test(line)){
   if(stage!==0||line!=="running 1 test")throw Error("Exactly one libtest case required");
   stage=1;
  }else if(/^test \S+ \.\.\./u.test(line)){
   if(stage!==1||line!=="test "+filter+" ... "+expected)throw Error("Exact completed libtest case required");
   stage=2;
  }else if(line.startsWith("test result:")){
   const summary=/^test result: (ok|FAILED)\. ([01]) passed; ([01]) failed; 0 ignored; 0 measured; (?:0|[1-9]\d*) filtered out(?:; finished in \d+(?:\.\d+)?s)?$/u.exec(line);
   if(stage!==2||summary?.[1]!==expected||summary[2]!==String(Number(passed))||summary[3]!==String(Number(!passed)))throw Error("Exact libtest summary required");
   stage=3;
  }
 }
 if(stage!==3)throw Error("Incomplete libtest terminal");
 return Object.freeze({verdict:passed?"passed":"failed",exitCode:capture.status,executed:1,ignored:0,executableDigest,
  terminalDigest:digest(JSON.stringify([capture.status,capture.stdout,capture.stderr]))});
}

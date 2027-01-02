import assert from "node:assert/strict";
import {spawn} from "node:child_process";
import {lstat,readFile} from "node:fs/promises";
import {isAbsolute,join,resolve} from "node:path";
import {runBimSourceHandoffV1} from "./bim-candidate-source-run.ts";
import {establishedNativeFollowups} from "./bim-release-successor.ts";
import {repairedSuccessorSourceLayersV1} from "./bim-repaired-release-layers.ts";
import {withBimContinuationLeaseV1} from "./bim-lock-continuation.ts";
import {inspectLturnRoutePlanV1,lturnRoutePlanV1,schedulePlanV1} from "./bim-ifc-lturn-route-plan.ts";

const digest=/^[a-f0-9]{64}$/u,sha=(bytes:Uint8Array)=>Bun.SHA256.hash(bytes,"hex");
type Input=Readonly<{folder:string;workspace:string;previewPin:string;signal:AbortSignal}>;
type Ports=Readonly<{read(path:string):Promise<Uint8Array|undefined>;execute(script:string,args:string[]):Promise<void>;lease<T>(path:string,body:()=>Promise<T>):Promise<T>}>;

/** \u{1f512} Runs the source phase while its caller holds the IFC successor watch lease. */
export async function runCombinedSourceHandoffWithWatchLeaseV1(input:Input,ports:Ports){
 const {folder,workspace,previewPin,signal}=input,root=join(folder,"\u{1f5d1}\uFE0Fgenerated"),p=lturnRoutePlanV1;
 assert.ok(isAbsolute(folder)&&resolve(folder)===folder&&isAbsolute(workspace)&&resolve(workspace)===workspace&&digest.test(previewPin),"Expected exact owned source inputs and preview pin");
 return ports.lease(join(root,"bim-lock-continuation-owner"),async()=>{
  const required=async(path:string)=>{signal.throwIfAborted();const bytes=await ports.read(path);signal.throwIfAborted();assert.ok(bytes,"Missing approved source input: "+path);return bytes};
  const selectionBytes=await required(join(root,"bim-release-selection-r09.json"));assert.equal(sha(selectionBytes),p.selection,"Approved source selection changed");
  const selection=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(selectionBytes));
  const baseline=repairedSuccessorSourceLayersV1(folder,selection.reviewPin),prior=baseline.slice(0,5),previewPath=prior.at(-1)?.output;
  assert.ok(previewPath&&previewPath===join(root,"bim-candidate-source-ifc-preview.json"));
  assert.equal(sha(await required(previewPath)),previewPin,"Published preview receipt changed");
  for(const path of [join(root,"bim-candidate-source.json"),...prior.map(layer=>layer.output)])await required(path);
  const plan=await inspectLturnRoutePlanV1(folder,workspace,ports.read,signal,"schedule");
  assert.ok(plan.status==="source-stage-ready"||plan.status==="source-ready","Approved predecessor source is not complete");
  const outline=join(root,schedulePlanV1.outline),final=join(root,schedulePlanV1.final),review=join(root,schedulePlanV1.reviewName),tooling=baseline[6]!;
  const layers=[...prior,{review,reviewPin:schedulePlanV1.review,output:outline},{...tooling,output:final}];
  const execute=async(script:string,args:string[])=>{
   signal.throwIfAborted();assert.equal(script,"bim-candidate-layer.ts","Only the final two source layers may execute");
   if(args[4]===outline)assert.deepEqual(args,[previewPath,previewPin,review,schedulePlanV1.review,outline]);
   else if(args[4]===final)assert.deepEqual(args,[outline,sha(await required(outline)),tooling.review,tooling.reviewPin,final]);
   else throw Error("Unexpected combined source output");
   await ports.execute(script,args);
  };
  const result=await runBimSourceHandoffV1({root,anchorPath:join(root,"anw-source.json"),anchorPin:p.anchor,reportPath:join(root,"bim-lock-verification-frozen-anw-pre-landing.json"),reportPin:p.report,reviewPin:p.inventory,followups:establishedNativeFollowups,layers,signal},{read:ports.read,execute});
  assert.equal(result.path,final);signal.throwIfAborted();
  return {sourcePath:result.path,sourcePin:result.pin,sourceDigest:result.source.digest,reviewPin:schedulePlanV1.review,profile:schedulePlanV1.profile};
 });
}
/** \u{1f6aa} Serializes the standalone source phase in the same watch-then-continuation order as the direct release. */
export async function runCombinedSourceHandoffV1(input:Input,ports:Ports){
 assert.ok(isAbsolute(input.folder)&&resolve(input.folder)===input.folder&&isAbsolute(input.workspace)&&resolve(input.workspace)===input.workspace&&digest.test(input.previewPin),"Expected exact owned source inputs and preview pin");
 return ports.lease(join(input.folder,"\u{1f5d1}\uFE0Fgenerated","bim-ifc-successor-watch-owner"),()=>runCombinedSourceHandoffWithWatchLeaseV1(input,ports));
}
async function main(){
 const [previewPin,...extra]=process.argv.slice(2);assert.ok(previewPin&&digest.test(previewPin)&&extra.length===0,"Provide exact published IFC preview SHA-256");
 const folder=import.meta.dirname,workspace=process.cwd(),controller=new AbortController(),signal=controller.signal,stop=()=>controller.abort(Error("Combined source handoff cancelled"));process.once("SIGINT",stop);process.once("SIGTERM",stop);
 const read=async(path:string)=>{signal.throwIfAborted();try{assert.ok((await lstat(path)).isFile(),"Expected an owned physical file");return await readFile(path,{signal})}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error}};
 const execute=async(script:string,args:string[])=>{signal.throwIfAborted();const child=spawn("repo",["tools","exec","--light","bun","--",join(folder,script),...args],{signal,stdio:"inherit",env:{...process.env,SEMIO_LANGUAGE:"en"}});const status=await new Promise<number|null>((done,fail)=>{child.once("error",fail);child.once("close",done)});assert.equal(status,0,"BIM source layer failed")};
 try{console.log(JSON.stringify(await runCombinedSourceHandoffV1({folder,workspace,previewPin,signal},{read,execute,lease:withBimContinuationLeaseV1})))}finally{process.off("SIGINT",stop);process.off("SIGTERM",stop)}
}
if(import.meta.main)await main();

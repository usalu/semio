import assert from "node:assert/strict";
import {spawn} from "node:child_process";
import {lstat,readFile} from "node:fs/promises";
import {isAbsolute,join} from "node:path";
import {runBimSourceHandoffV1} from "./bim-candidate-source-run.ts";
import {establishedNativeFollowups} from "./bim-release-successor.ts";
import {repairedSuccessorSourceLayersV1} from "./bim-repaired-release-layers.ts";
import {withBimContinuationLeaseV1} from "./bim-lock-continuation.ts";
import type {IfcScopeRuntimeV1} from "./bim-ifc-scope-evidence.ts";
import {inspectBimIfcSuccessorV1,ifcSuccessorNamesV1} from "./bim-ifc-successor-preflight.ts";

const digest=/^[a-f0-9]{64}$/u;
const sha=(bytes:Uint8Array)=>Bun.SHA256.hash(bytes,"hex");
const parse=(bytes:Uint8Array)=>JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes));
export const ifcSuccessorReviewNameV1="bim-release-review-r09-ifc-9b1f5bbd5b0c32e7c70e.json";
export const ifcSuccessorReviewPinV1="9b1f5bbd5b0c32e7c70e5a073ecca0784f178f1278fbbf1cc3ca2c632ea4af69";
const selectionPin="1c997d5584cae6b1dba4ab624fbbd070bc60ff55de9c256c044de04dbc0a70ce";
const anchorPin="6f733090ecfaac5e3da21aeb6ecb79dfd030d2ddbdd480d51d8a706bdc547eaf";
const reportPin="63bc94f44fbc4bfd00362ec7bbbe5a543ea514594992e1daf962565fa567035a";
const inventoryPin="f798f3a0fbe288014e0e2a422db3cff93ed65a205c8d045b582696cebc412f5a";
const r09ReviewPin="66996cce4c4ac6e325b255363c6b0c96d63738a796b3a6b36ec3490676f5a87a";
const sourceRunnerPin="d0d58902896b393bcaffd5acc85fef2f0276619b9ae5b966c7770d945c59e0ac";
const successorRunnerPin="923268659d101c08035c850292b833f0aec0b71e12b722198003a90993db8c52";
const resolver="20261231T160934492Z-52946-eoa579";
type ScopeInput={root:string;sourcePin:string;candidatePin:string;buildPin:string;signal:AbortSignal;expectedRuntime:IfcScopeRuntimeV1};
type Ports={
 read(path:string):Promise<Uint8Array|undefined>;
 execute(script:string,args:string[]):Promise<void>;
 lease<T>(path:string,body:()=>Promise<T>):Promise<T>;
 artifacts(sourcePin:string):Promise<IfcScopeRuntimeV1&{candidatePin:string;build:{pin:string}}>;
 evidence(sourcePin:string):Promise<void>;
 column(sourcePin:string,candidatePin:string):Promise<{path:string;pin:string}>;
 slab(sourcePin:string,candidatePin:string):Promise<{path:string;pin:string}>;
 section(sourcePin:string,candidatePin:string):Promise<{path:string;pin:string}>;
 wall(sourcePin:string,candidatePin:string):Promise<{path:string;pin:string}>;
 beam(sourcePin:string,candidatePin:string):Promise<{path:string;pin:string}>;
 opening(sourcePin:string,candidatePin:string):Promise<{path:string;pin:string}>;
 roof(sourcePin:string,candidatePin:string):Promise<{path:string;pin:string}>;
 scopeRead(input:ScopeInput):Promise<{path:string;pin:string}|undefined>;
 scopePublish(input:ScopeInput,proofs:{column:{path:string;pin:string};slab:{path:string;pin:string};section:{path:string;pin:string};wall:{path:string;pin:string};beam:{path:string;pin:string};opening:{path:string;pin:string};roof:{path:string;pin:string}}):Promise<{path:string;pin:string}>;
};

/** 🔒 Continues only the exact approved r09 chain with the separately reviewed IFC layer. */
export async function runBimIfcSuccessorHandoffV1(input:{folder:string;workspace:string;previewPin:string;signal:AbortSignal},ports:Ports){
 const {folder,workspace,previewPin,signal}=input,root=join(folder,"🗑️generated");
 assert.ok(isAbsolute(folder)&&isAbsolute(workspace)&&digest.test(previewPin),"Expected exact workspace and preview pin");
 const required=async(path:string)=>{signal.throwIfAborted();const value=await ports.read(path);assert.ok(value,"Missing guarded handoff input: "+path);return value};
 const pinned=async(path:string,pin:string)=>{const value=await required(path);assert.equal(sha(value),pin,"Guarded handoff input changed: "+path);return parse(value)};
 return ports.lease(join(root,"bim-lock-continuation-owner"),async()=>{
  signal.throwIfAborted();
  const native=parse(await required(join(workspace,".cache","f","runs",resolver,"run.json")));
  assert.ok(native.id===resolver&&native.state==="finished"&&native.exitCode===0,"Native resolver did not finish");
  const selection=await pinned(join(root,"bim-release-selection-r09.json"),selectionPin);
  assert.ok(selection.schema==="semio.bim.release-revision/v1"&&selection.revision==="r09"&&selection.anchorPin===anchorPin&&selection.reviewPin===r09ReviewPin,"Unexpected approved r09 selection");
  const reportPath=join(root,"bim-lock-verification-frozen-anw-pre-landing.json"),report=await pinned(reportPath,reportPin);
  assert.equal(report.nativeCustody?.id,resolver,"Report belongs to another native run");
  assert.equal(sha(await required(join(folder,"bim-candidate-source-run.ts"))),sourceRunnerPin,"Source handoff runner changed");
  assert.equal(sha(await required(join(folder,"bim-release-successor.ts"))),successorRunnerPin,"Source layer selector changed");
  assert.equal(sha(await required(join(folder,"bim-repaired-release-layers.ts"))),"31eed471804fe9f1abf67580d1fdc069ea65ca2d92a8f7dbf60d2ae41aa1c10b","Repaired source selector changed");
  const anchorPath=join(root,"anw-source.json");await pinned(anchorPath,anchorPin);
  const reviewPath=join(root,ifcSuccessorReviewNameV1),draftPath=join(root,"bim-release-review-r09-column-c072277ebc81-5696d0f186e5-3e4ca14e6a7d-59ed9ce01a54.json"),toolingPath=join(folder,"bim-tooling-projection-layer-review.json");
  const planned=await inspectBimIfcSuccessorV1({root,draftPath,reviewPath,reviewPin:ifcSuccessorReviewPinV1,toolingPath,previewPin,reportPin,approvalPin:inventoryPin,signal},ports.read);
  assert.equal(planned.status,"preflight-only","Exact published IFC preview and predecessor are required");
  if(planned.status!=="preflight-only")throw Error("IFC successor preflight unavailable");
  const prior=repairedSuccessorSourceLayersV1(folder,selection.reviewPin).slice(0,5);
  assert.equal(prior.at(-1)?.output,join(root,ifcSuccessorNamesV1.preview),"Unexpected IFC preview layer");
  for(const path of [join(root,"bim-candidate-source.json"),...prior.map(layer=>layer.output)])await required(path);
  const baseline=repairedSuccessorSourceLayersV1(folder,selection.reviewPin);
  const layers=[...prior,{review:reviewPath,reviewPin:ifcSuccessorReviewPinV1,output:planned.outputs[0]!},
   {...baseline[6]!,output:planned.outputs[1]!}];
  const execute=async(script:string,args:string[])=>{
   signal.throwIfAborted();assert.equal(script,"bim-candidate-layer.ts","Earlier source layers must already exist");
   const output=args[4];assert.ok(output===planned.outputs[0]||output===planned.outputs[1],"Unexpected successor output");
   if(output===planned.outputs[0])assert.deepEqual(args,[planned.previewPath,previewPin,reviewPath,ifcSuccessorReviewPinV1,planned.outputs[0]]);
   else {
    const parent=await required(planned.outputs[0]!);
    assert.deepEqual(args,[planned.outputs[0],sha(parent),toolingPath,baseline[6]!.reviewPin,planned.outputs[1]]);
   }
   await ports.execute(script,args);
  };
  const source=await runBimSourceHandoffV1({root,anchorPath,anchorPin,reportPath,reportPin,reviewPin:inventoryPin,followups:establishedNativeFollowups,layers,signal},{read:ports.read,execute});
  assert.equal(source.path,planned.outputs[1],"Unexpected final IFC successor receipt");
  signal.throwIfAborted();
  const artifact=await ports.artifacts(source.pin);assert.match(artifact.candidatePin,digest);assert.match(artifact.build.pin,digest);
  const {sourceCut,componentSha256,releaseSha256}=artifact;
  const expectedRuntime={sourceCut,componentSha256,releaseSha256};
  assert.ok(Object.values(expectedRuntime).every(pin=>typeof pin==="string"&&digest.test(pin)),"Expected verified IFC runtime artifacts");
  const scopeInput={root,sourcePin:source.pin,candidatePin:artifact.candidatePin,buildPin:artifact.build.pin,signal,expectedRuntime};
  const receipt=(value:{path:string;pin:string})=>{assert.ok(isAbsolute(value.path)&&digest.test(value.pin),"Invalid IFC scope receipt");return value};
  let scope=await ports.scopeRead(scopeInput);
  if(!scope){
   const column=receipt(await ports.column(source.pin,artifact.candidatePin));
   const slab=receipt(await ports.slab(source.pin,artifact.candidatePin));
   const section=receipt(await ports.section(source.pin,artifact.candidatePin));
   const wall=receipt(await ports.wall(source.pin,artifact.candidatePin));
   const beam=receipt(await ports.beam(source.pin,artifact.candidatePin));
   const opening=receipt(await ports.opening(source.pin,artifact.candidatePin));
   const roof=receipt(await ports.roof(source.pin,artifact.candidatePin));
   scope=await ports.scopePublish(scopeInput,{column,slab,section,wall,beam,opening,roof});
  }
  receipt(scope);signal.throwIfAborted();
  await ports.evidence(source.pin);
  signal.throwIfAborted();
  return {sourcePin:source.pin,candidatePin:artifact.candidatePin,buildPin:artifact.build.pin,scope,selectionPin,reportPin,reviewPin:ifcSuccessorReviewPinV1};
 });
}

/** 🔎 Inspects the actual ticket inputs without a lease, source writes or build execution. */
export async function inspectBimIfcSuccessorActualV1(previewPin:string|undefined,signal:AbortSignal){
 const folder=import.meta.dirname,root=join(folder,"🗑️generated");
 const read=async(path:string)=>{signal.throwIfAborted();try{assert.ok((await lstat(path)).isFile(),"Expected an owned physical file");return await readFile(path,{signal})}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error}};
 return inspectBimIfcSuccessorV1({root,draftPath:join(root,"bim-release-review-r09-column-c072277ebc81-5696d0f186e5-3e4ca14e6a7d-59ed9ce01a54.json"),reviewPath:join(root,ifcSuccessorReviewNameV1),reviewPin:ifcSuccessorReviewPinV1,toolingPath:join(folder,"bim-tooling-projection-layer-review.json"),previewPin,reportPin,approvalPin:inventoryPin,signal},read);
}

async function main(){
 if(process.argv[2]==="--inspect"){
  const [,previewPin,...extra]=process.argv.slice(2);assert.ok(extra.length===0&&(!previewPin||digest.test(previewPin)),"Provide at most the exact IFC preview pin");
  console.log(JSON.stringify(await inspectBimIfcSuccessorActualV1(previewPin,new AbortController().signal)));return;
 }
 const [previewPin,...extra]=process.argv.slice(2);
 assert.ok(previewPin&&digest.test(previewPin)&&extra.length===0,"Provide the exact already-published IFC preview receipt SHA-256");
 const folder=import.meta.dirname,workspace=process.cwd(),controller=new AbortController(),signal=controller.signal;
 const stop=()=>controller.abort(new Error("IFC successor handoff cancelled"));
 process.once("SIGINT",stop);process.once("SIGTERM",stop);
 const read=async(path:string)=>{signal.throwIfAborted();try{assert.ok((await lstat(path)).isFile(),"Expected an owned physical file");return await readFile(path,{signal})}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error}};
 const execute=async(script:string,args:string[])=>{signal.throwIfAborted();const child=spawn("repo",["tools","exec","--light","bun","--",join(folder,script),...args],{signal,stdio:"inherit",env:{...process.env,SEMIO_LANGUAGE:"en"}});const status=await new Promise<number|null>((done,fail)=>{child.once("error",fail);child.once("close",done)});assert.equal(status,0,"BIM stage failed: "+script)};
 try {
  const result=await runBimIfcSuccessorHandoffV1({folder,workspace,previewPin,signal},{
   read,execute,lease:withBimContinuationLeaseV1,
   artifacts:async sourcePin=>(await import("./bim-candidate-artifacts.ts")).collectBimCandidateArtifactsV1(sourcePin,signal),
   scopeRead:async input=>{
    const [scope,evidence]=await Promise.all([import("./bim-ifc-scope-evidence.ts"),import("./bim-candidate-evidence.ts")]);
    return scope.readVerifiedIfcScopeEvidenceV1(input,path=>evidence.readBimReleaseEvidenceFileV1(path,signal),{allowMissing:true,expectedRuntime:input.expectedRuntime});
   },
   scopePublish:async(input,proofs)=>{
    const [scope,evidence]=await Promise.all([import("./bim-ifc-scope-evidence.ts"),import("./bim-candidate-evidence.ts")]);
    return scope.publishVerifiedIfcScopeEvidenceV1(input,proofs,path=>evidence.readBimReleaseEvidenceFileV1(path,signal),input.expectedRuntime);
   },
   evidence:sourcePin=>execute("bim-candidate-evidence.ts",[sourcePin]),
   column:(sourcePin,candidatePin)=>(import("./bim-ifc-column-placement-proof.ts")).then(module=>module.ifcColumnPlacementProofV1(sourcePin,candidatePin,signal)),
   slab:(sourcePin,candidatePin)=>(import("./bim-ifc-slab-placement-proof.ts")).then(module=>module.ifcSlabPlacementProofV1(sourcePin,candidatePin,signal)),
   section:(sourcePin,candidatePin)=>(import("./bim-section-pagination-proof.ts")).then(module=>module.sectionPaginationProofV1(sourcePin,candidatePin,signal)),
   wall:(sourcePin,candidatePin)=>(import("./bim-ifc-wall-body-proof.ts")).then(module=>module.ifcWallBodyProofV1(sourcePin,candidatePin,signal)),
   beam:(sourcePin,candidatePin)=>(import("./bim-ifc-beam-body-proof.ts")).then(module=>module.ifcBeamBodyProofV1(sourcePin,candidatePin,signal)),
   opening:(sourcePin,candidatePin)=>(import("./bim-ifc-opening-body-proof.ts")).then(module=>module.ifcOpeningBodyProofV1(sourcePin,candidatePin,signal)),
   roof:(sourcePin,candidatePin)=>(import("./bim-ifc-roof-body-proof.ts")).then(module=>module.ifcRoofBodyProofV1(sourcePin,candidatePin,signal)),
  });
  console.log(JSON.stringify({status:"ifc-successor-evidence-ready",...result}));
 } finally {process.off("SIGINT",stop);process.off("SIGTERM",stop)}
}
if(import.meta.main)await main();

import type {GenerationImplementationInputV1} from "../../🕰️generations/🔌️load/🟨️.mjs";
import ownedCaptureSchema from "../../../../../../../../🔨️modules/🏃️process/🎛️owned-execution/📥️capture/🧬️schema/🔣️.json" with {type:"json"};
import currentCatalogueTransport from "../../🕰️generations/📖️documents/📡️worker/🔣️.json" with {type:"json"};
import {isAbsolute} from "node:path";
import refusalSchema from "./🧬️schema/🔣️.json" with {type:"json"};
import {captureOwnedCommandResultV1,finishOwnedCommandChannelInputV1,readOwnedCommandChannelLineV1,readOwnedCommandChannelTerminalV1,streamOwnedCommandChannelV1,withOwnedCommandChannelV1,writeOwnedCommandChannelV1,type OwnedCommandOutputSinkV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {checkResourceLeaseControl, type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {withRequestedIssuedResourceControlV1,requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {profileMarkV1,profilePhaseV1} from "../../../⏱️profile/🟨️.mjs";
import type {BuildGraphV1, BuildProjectV1} from "../../📋️model/🟦️.ts";
import transport from "../📡️worker/🔣️.json" with {type:"json"};

import assemblyTransport from "../🧩️assembly/🔣️.json" with {type:"json"};
import type {GenerationAssemblyV1} from "../../🕰️generations/🔌️load/🟨️.mjs";
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

export const worker = transport.definitions.Worker.const;
export const message = "Invalid native build graph projection / Ungültige native Build-Graph-Projektion";
export const PROJECTION_REFUSALS_V1=refusalSchema.definitions.Refusals.const as Readonly<Record<string,{readonly en:string;readonly de:string}>>;

/** 🚫️ The refusal of one projection answer: the authored message and the named reason in both languages, with the observed cause. */
export function projectionRefusalV1(code:string,cause?:unknown):Error{
 const row=PROJECTION_REFUSALS_V1[code];
 if(row===undefined)throw Error(`unknown projection refusal ${code}`);
 const head=(cause as {head?:unknown}|undefined)?.head;
 return Error(`${message} [${code}]: ${row.en} / ${row.de}${typeof head==="string"&&head!==""?` — ${head}`:""}`,{cause});
}

/** ⚖️ Judges one captured worker result: exit 0 is an answer (a notice on stderr is no failure), the agreed decline status with no answer is a decline that takes the fallback, and anything else (another status, a signal, a decline with an answer) is a refusal named `code` that carries the stderr head.
 * @see ./🧪️tests/🟦️.ts */
export function judgeWorkerResultV1(result:Readonly<{status:number|null;signal:string|null;stdout:string;stderr:string}>,decline:number,code:"worker-status"|"current-status"="worker-status"):Readonly<{kind:"answer";stdout:string}|{kind:"decline"}>{
 if(result.status===decline&&result.signal===null&&result.stdout==="")return{kind:"decline"};
 if(result.status!==0||result.signal!==null)throw projectionRefusalV1(code,{status:result.status,signal:result.signal,stdoutBytes:Buffer.byteLength(result.stdout),stderrBytes:Buffer.byteLength(result.stderr),head:result.stderr.slice(0,400)});
 return{kind:"answer",stdout:result.stdout};
}

/** 🔒️ Resolves the exact graph worker bound by the native launcher. */
export async function projectionExecutableV1(root:string):Promise<string|undefined>{
 if(process.env[worker.environment]!=="1")return undefined;
 const configured=process.env.SEMIO_TOOL_REPO;
 if(!configured||!isAbsolute(configured))return undefined;
 const {registeredToolExecutableV1}=await import("../../../../../../../../🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts");
 try{const executable=registeredToolExecutableV1("repo",root);return executable===configured?executable:undefined;}
 catch(error){if((error as {code?:string}).code==="tool-missing")return undefined;throw error;}
}

/** 📥️ Sends one bounded request to the graph worker selected by the Original. */
export async function project(root: string, request: object, original: ScriptInvocation, control: ResourceLeaseControl): Promise<Record<string, unknown> | undefined> {
 const executable=await projectionExecutableV1(root);
 if(executable===undefined)return undefined;
 return sendProjection(root,executable,worker.argument,Buffer.from(JSON.stringify(request)),original,control);
}

/** 📮️ Sends one authored graph transport to the verified process under the issued reader. */
export async function sendProjection(root:string,executable:string,argument:string,source:Buffer,original:ScriptInvocation,control:ResourceLeaseControl):Promise<Record<string,unknown>|undefined>{
 requireIssuedResourceControlInvocationV1(control, original);
 checkResourceLeaseControl(control);
 if (source.length > worker.maximumBytes) return undefined;
 const result = await captureOwnedCommandResultV1(executable,[argument],root,{
  control, input:{version:1,base64:source.toString("base64")},
  env:{}, output:{maximumBytes:worker.maximumBytes+1,maximumLines:1},
 });
 checkResourceLeaseControl(control);
 requireIssuedResourceControlInvocationV1(control, original);
 const verdict = judgeWorkerResultV1(result, worker.unavailable);
 if (verdict.kind === "decline") return undefined;
 const answer = JSON.parse(verdict.stdout);
 if (!answer || answer.version !== 1 || Object.keys(answer).length !== 2) throw projectionRefusalV1("worker-answer");
 return answer;
}

/** 🌊️ Streams one admitted graph query document through the native renderer and original sink. */
export async function streamNativeBuildGraphV1(root:string,graph:BuildGraphV1|BuildProjectV1,original:ScriptInvocation,control:ResourceLeaseControl,output:OwnedCommandOutputSinkV1):Promise<boolean>{
 const executable=await projectionExecutableV1(root);
 if(executable===undefined)return false;
 requireIssuedResourceControlInvocationV1(control,original);
 const policy=transport.definitions.Stream.const,{writeJsonStreamV1}=await import("../../🕰️generations/🌊️json-stream/🟨️.mjs");
 await profilePhaseV1("graph.native-stream",()=>withRequestedIssuedResourceControlV1(control,policy.maximumMilliseconds,async reader=>{
  const result=await withOwnedCommandChannelV1(executable,[policy.argument],root,{control:reader,env:{},output:{maximumBytes:4096,maximumLines:4}},async channel=>{
   if(await readOwnedCommandChannelLineV1(channel)!==policy.ready)throw projectionRefusalV1("stream-ready");
   await streamOwnedCommandChannelV1(channel,{stdout:output,stderr:{write(_text,complete){complete(projectionRefusalV1("stream-stderr"));}},streamInput:true});
   await writeJsonStreamV1(graph,async text=>{
    const bytes=Buffer.from(text);
    for(let offset=0;offset<bytes.length;offset+=policy.chunkBytes){
     checkResourceLeaseControl(reader);
     await writeOwnedCommandChannelV1(channel,{version:1,base64:bytes.subarray(offset,offset+policy.chunkBytes).toString("base64")});
    }
   },{indent:0,chunkCharacters:policy.chunkBytes,signal:reader.signal});
   await finishOwnedCommandChannelInputV1(channel);
   const terminal=await readOwnedCommandChannelTerminalV1(channel);
   if(terminal.status!==0||terminal.signal!==null)throw projectionRefusalV1("stream-terminal");
  });
  if(result.capture.status!==0||result.capture.signal!==null)throw projectionRefusalV1("capture-status");
 }));
 checkResourceLeaseControl(control);
 requireIssuedResourceControlInvocationV1(control,original);
 profileMarkV1("graph.native-stream.served");
 return true;
}

/** 🧩️ Sends bounded records from a live shared reader for Rust to reconstruct a graph or select one project. */
export async function nativeBuildGraphAssemblyV1(root:string,original:ScriptInvocation,output:OwnedCommandOutputSinkV1,describe:(rows:NonNullable<BuildGraphV1["unavailable"]>)=>Promise<unknown>){
 const executable=await projectionExecutableV1(root);
 if(executable===undefined)return undefined;
 const policy=assemblyTransport.definitions.Policy.const,{writeJsonStreamV1}=await import("../../🕰️generations/🌊️json-stream/🟨️.mjs");
 return async (source:GenerationAssemblyV1,actual:unknown):Promise<boolean>=>{
  const control=actual as ResourceLeaseControl,oversize=refuseBuildV1("invalid","graph.native-graph-assembly-exceeds-its-finite-stream");
  const argument=source.scope?policy.projectArgument:policy.argument,hello=source.scope?policy.projectReady:policy.ready;
  const phase=source.scope?"graph.native-project-assembly":"graph.native-assembly";
  requireIssuedResourceControlInvocationV1(control,original);
  try{
   return await profilePhaseV1(phase,()=>withRequestedIssuedResourceControlV1(control,policy.maximumMilliseconds,async reader=>{
    const result=await withOwnedCommandChannelV1(executable,[argument],root,{control:reader,env:{},output:{maximumBytes:4096,maximumLines:4}},async channel=>{
     const ready=await readOwnedCommandChannelLineV1(channel);
     if(ready===undefined)return false;
     if(ready!==hello)throw projectionRefusalV1("hello");
     await streamOwnedCommandChannelV1(channel,{stdout:output,stderr:{write(_text,complete){complete(projectionRefusalV1("stream-stderr"));}},streamInput:true});
     let streamBytes=0;
     const record=async (value:object)=>{
      let lineBytes=0;
      const send=async (text:string)=>{
       const bytes=Buffer.from(text);
       lineBytes+=bytes.length;streamBytes+=bytes.length;
       if(lineBytes>policy.maximumLineBytes||streamBytes>policy.maximumStreamBytes)throw oversize;
       for(let at=0;at<bytes.length;at+=policy.chunkBytes){
        checkResourceLeaseControl(reader);
        await writeOwnedCommandChannelV1(channel,{version:1,base64:bytes.subarray(at,at+policy.chunkBytes).toString("base64")});
       }
      };
      await writeJsonStreamV1(value,send,{indent:0,chunkCharacters:policy.chunkBytes,signal:reader.signal});
      await send("\n");
     };
     await record({kind:"begin",registry:source.registry,...source.witness,...source.scope?{scope:source.scope}:{}});
     const tail=await source.read(async projects=>{
      for(const [name,project] of Object.entries(projects)){
       const owner=Object.hasOwn(source.owners,name)?source.owners[name]:undefined;
       if(owner?.kind!=="project")throw projectionRefusalV1("owner-kind");
       await record({kind:"member",name,fragment:owner.fragment,project});
      }
     });
     const unavailable=tail.unavailable;
     await record({kind:"end",dependencies:tail.dependencies,namedInputs:source.namedInputs,externalNodes:tail.externalNodes,unavailable});
     await describe(unavailable);
     await finishOwnedCommandChannelInputV1(channel);
     const terminal=await readOwnedCommandChannelTerminalV1(channel);
     if(terminal.status===worker.unavailable&&terminal.signal===null)return false;
     if(terminal.status!==0||terminal.signal!==null)throw projectionRefusalV1("stream-terminal");
     return true;
    });
    checkResourceLeaseControl(control);
    requireIssuedResourceControlInvocationV1(control,original);
    if(!result.value)return false;
    if(result.capture.status!==0||result.capture.signal!==null)throw projectionRefusalV1("capture-status");
    profileMarkV1(phase+".served");
    return true;
   }));
  }catch(error){if(error===oversize)return false;throw error;}
 };
}

/** 📇️ Projects catalogue names from the graph held by the original admitted invocation. */
export async function nativeCatalogueNamesV1(root:string,subject:"projects"|"targets",projects:readonly {name:string;targets:readonly string[]}[],original:ScriptInvocation,control:ResourceLeaseControl):Promise<string[]|undefined>{
 if(process.env[worker.environment]!=="1")return undefined;
 const rows=subject==="projects"?[projects.map(row=>row.name)]:projects.map(row=>row.targets);
 const answer=await profilePhaseV1("graph.native-catalogue",()=>project(root,{version:1,operation:"catalogue",subject,rows},original,control));
 if(answer===undefined)return undefined;
 if(!Array.isArray(answer.names)||answer.names.some(name=>typeof name!=="string"))throw projectionRefusalV1("names-shape");
 profileMarkV1("graph.native-catalogue.served");
 return answer.names as string[];
}

export type CataloguePresentationV1="json"|"text";
export type SealedCatalogueResultV1=Readonly<{unavailable:NonNullable<BuildGraphV1["unavailable"]>} & ({names:string[];document?:never}|{document:string;names?:never})>;

type CurrentGenerationV1=Readonly<{generation:number;owners:number;modifiedMs:number|null;stale:boolean}>;
export type CurrentCatalogueResponseV1=CurrentGenerationV1&Readonly<{graph:SealedCatalogueResultV1}>;
type PackedProjectFragmentV1=Readonly<{sha256:string;base64:string}>;
export type CurrentProjectSourceV1=Readonly<{root:string;membership:string;member:PackedProjectFragmentV1;global:PackedProjectFragmentV1}>;
export type CurrentProjectMemberV1=Readonly<{name:string;root:string;member:PackedProjectFragmentV1}>;
export type CurrentProjectInventoryRefV1=Readonly<{namespace:"build-input-closures"|"build-lock-closures";digest:string}>;
export type CurrentProjectInventoryV1=CurrentProjectInventoryRefV1&Readonly<{base64:string}>;
type CurrentProjectionSelectionV1=Readonly<{
 subject:"projects"|"targets"|"project";presentation:"names"|CataloguePresentationV1;name?:string;witness?:string;
 selectMembers?:readonly string[];attestMembers?:readonly string[];
 selectInputs?:readonly CurrentProjectInventoryRefV1[];attestInputs?:readonly CurrentProjectInventoryRefV1[];
}>;
type CurrentProjectionResultV1=Omit<CurrentGenerationV1,"stale">&Readonly<{
 stale?:boolean;catalogue?:unknown;projectSource?:CurrentProjectSourceV1;memberSources?:readonly CurrentProjectMemberV1[];
 inventorySources?:readonly CurrentProjectInventoryV1[];witness?:string;
}>;
type CurrentProjectionActorV1=(selection:CurrentProjectionSelectionV1,implementation:GenerationImplementationInputV1,span?:string)=>Promise<CurrentProjectionResultV1|undefined>;

async function bindCurrentProjectionV1(root:string,original:ScriptInvocation,control:ResourceLeaseControl){
 const policy=currentCatalogueTransport.definitions.Policy.const;
 if(process.env[policy.environment]!==String(policy.version))return undefined;
 requireIssuedResourceControlInvocationV1(control,original);
 checkResourceLeaseControl(control);
 const executable=await projectionExecutableV1(root);
 if(executable===undefined)return undefined;
 return async<T>(phase:string,observe:(actor:CurrentProjectionActorV1)=>Promise<T|undefined>)=>{
  const {withExistingRepositoryGraphStoreV1}=await import("../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts");
  return profilePhaseV1(phase,()=>withExistingRepositoryGraphStoreV1(root,original,control,store=>observe(async(selection,implementation,span=phase)=>{
   const request={version:policy.version,...selection,...store,workspace:root,implementation};
   const source=Buffer.from(JSON.stringify(request));
   if(source.length>(implementation.mode==="captured"?policy.maximumInputBytes:policy.maximumRetainedInputBytes)||validateJsonSchemaSubset(currentCatalogueTransport.definitions.Request,request,currentCatalogueTransport).length)return undefined;
   const result=await captureOwnedCommandResultV1(executable,[policy.argument],root,{
    control,input:{version:1,base64:source.toString("base64")},env:{SEMIO_REPO_PROFILE:"0"},output:{maximumBytes:Math.min(policy.maximumOutputBytes,ownedCaptureSchema.properties.stdout.maxLength),maximumLines:1},
   });
   requireIssuedResourceControlInvocationV1(control,original);
   checkResourceLeaseControl(control);
   const verdict=judgeWorkerResultV1(result,75,"current-status");
   if(verdict.kind==="decline"){
    profileMarkV1(span+".unavailable");
    return undefined;
   }
   const answer=JSON.parse(verdict.stdout);
   if(validateJsonSchemaSubset(currentCatalogueTransport.definitions.Result,answer,currentCatalogueTransport).length)throw projectionRefusalV1("current-schema");
   return answer.current as CurrentProjectionResultV1;
  })));
 };
}

/** ⚡️ Binds the installed frontend to current catalogue reads under the Original's physical store path. */
export async function bindNativeCurrentCatalogueV1(root:string,subject:"projects"|"targets",original:ScriptInvocation,control:ResourceLeaseControl,
 presentation?:CataloguePresentationV1):Promise<((implementation:GenerationImplementationInputV1)=>Promise<CurrentCatalogueResponseV1|undefined>)|undefined>{
 const project=await bindCurrentProjectionV1(root,original,control);
 if(project===undefined)return undefined;
 return async implementation=>{
  const result=await project("graph.native-current-catalogue",actor=>actor({subject,presentation:presentation??"names"},implementation));
  if(result===undefined)return undefined;
  const {catalogue,generation,owners,modifiedMs,stale}=result;
  if(typeof stale!=="boolean"||validateJsonSchemaSubset(transport.definitions.SealedCatalogueResult,catalogue,transport).length||
     typeof catalogue!=="object"||catalogue===null||Boolean(presentation)!==("document" in catalogue))throw projectionRefusalV1("current-document");
  profileMarkV1("graph.native-current-catalogue.served");
  if(implementation.mode==="captured")profileMarkV1("graph.native-current-catalogue.capture-verified");
  if(implementation.mode==="workspace"||implementation.mode==="workspace-preflight")profileMarkV1("graph.native-current-catalogue.workspace-verified");
  if(implementation.mode==="workspace-preflight")profileMarkV1("graph.native-current-catalogue.preflight-verified");
  if(presentation)profileMarkV1("graph.native-catalogue-rendered");
  return{graph:catalogue as SealedCatalogueResultV1,generation,owners,modifiedMs,stale};
 };
}

/** 📦️ Tests the packed scope before funding Source verification, then binds acceptance to the same publication. */
export async function nativeCurrentProjectSourceV1<T>(root:string,name:string,original:ScriptInvocation,control:ResourceLeaseControl,
 select:(source:CurrentProjectSourceV1,generation:number,loadMembers:(names:readonly string[])=>Promise<readonly CurrentProjectMemberV1[]|undefined>,
 loadInputs:(inputs:readonly CurrentProjectInventoryRefV1[])=>Promise<readonly CurrentProjectInventoryV1[]|undefined>)=>Promise<T|undefined>):Promise<(CurrentGenerationV1&{value:T})|undefined>{
 const policy=currentCatalogueTransport.definitions.Policy.const;
 if(process.env[policy.projectEnvironment]!==String(policy.projectProtocol))return undefined;
 const project=await bindCurrentProjectionV1(root,original,control);
 if(project===undefined)return undefined;
 const phase="graph.native-current-project-source";
 const result=await project(phase,async actor=>{
  const scope={subject:"project",presentation:"names",name} as const,implementation={mode:"workspace"} as const;
  const probe=await profilePhaseV1(phase+".probe",()=>actor(scope,implementation,phase+".probe"));
  if(probe===undefined)return undefined;
  if(probe.projectSource===undefined||probe.witness===undefined||probe.stale!==undefined)throw projectionRefusalV1("probe-sources");
  const names=new Set<string>(),witness=probe.witness;
  let rounds=0,transferred=probe.projectSource.member.base64.length+probe.projectSource.global.base64.length;
  const loadMembers=async(requested:readonly string[])=>{
   checkResourceLeaseControl(control);
   if(++rounds>policy.maximumProjectRounds||requested.length+names.size>=policy.maximumProjectMembers||
      requested.some(member=>member===name||names.has(member)))return undefined;
   const batch=await profilePhaseV1(phase+".members",()=>actor({...scope,witness,selectMembers:requested},implementation,phase+".members"));
   if(batch===undefined)return undefined;
   const rows=batch.memberSources;
   if(rows===undefined||batch.witness!==witness||batch.generation!==probe.generation||batch.stale!==undefined||
      rows.length!==requested.length||rows.some((row,index)=>row.name!==requested[index]))throw projectionRefusalV1("rows-names");
   transferred+=rows.reduce((bytes,row)=>bytes+row.member.base64.length,0);
   if(transferred>policy.maximumProjectTransferBytes)return undefined;
   for(const member of requested)names.add(member);
   return rows;
  };
  let consumed:readonly CurrentProjectInventoryRefV1[]|undefined;
  const loadInputs=async(inputs:readonly CurrentProjectInventoryRefV1[])=>{
   checkResourceLeaseControl(control);
   if(consumed!==undefined||inputs.length>policy.maximumProjectInventories)return undefined;
   const source=await profilePhaseV1(phase+".inventories",()=>actor({...scope,witness,selectInputs:inputs},implementation,phase+".inventories"));
   if(source===undefined)return undefined;
   const rows=source.inventorySources;
   if(rows===undefined||source.witness!==witness||source.generation!==probe.generation||source.stale!==undefined||
      rows.length!==inputs.length||rows.some((row,index)=>row.namespace!==inputs[index]?.namespace||row.digest!==inputs[index]?.digest))throw projectionRefusalV1("rows-inputs");
   consumed=inputs;
   return rows;
  };
  const value=await select(probe.projectSource,probe.generation,loadMembers,loadInputs);
  if(value===undefined){profileMarkV1(phase+".scope-unavailable");return undefined;}
  const receipt=await profilePhaseV1(phase+".attestation",()=>actor({...scope,witness,...names.size?{attestMembers:[...names]}:{},
   ...consumed?{attestInputs:consumed}:{}},implementation,phase+".attestation"));
  if(receipt===undefined)return undefined;
  if(receipt.witness!==witness||receipt.generation!==probe.generation||typeof receipt.stale!=="boolean"||
     receipt.projectSource!==undefined||receipt.memberSources!==undefined||receipt.inventorySources!==undefined)throw projectionRefusalV1("receipt-sources");
  return{generation:receipt.generation,owners:receipt.owners,modifiedMs:receipt.modifiedMs,stale:receipt.stale,value};
 });
 if(result!==undefined)profileMarkV1(phase+".workspace-verified");
 return result;
}

/** 📜️ Projects or renders the authenticated manifest supplied by the live graph reader. */
export async function nativeSealedBuildCatalogueV1(root:string,subject:"projects"|"targets",sealed:Readonly<{document:string;sha256:string;identity:string;generation:number}>,original:ScriptInvocation,control:ResourceLeaseControl,presentation?:CataloguePresentationV1):Promise<SealedCatalogueResultV1|undefined>{
 const policy=transport.definitions.SealedCatalogue.const;
 if(process.env[policy.environment]!=="1")return undefined;
 const executable=await projectionExecutableV1(root);
 if(executable===undefined)return undefined;
 const render=process.env[policy.presentationEnvironment]==="1"?presentation:undefined;
 const {document,...witness}=sealed,header=JSON.stringify({version:1,subject,...witness,...render?{presentation:render}:{}});
 const headerBytes=Buffer.byteLength(header);
 if(headerBytes>policy.maximumHeaderBytes||headerBytes+1+Buffer.byteLength(document)>worker.maximumBytes)return undefined;
 const answer=await profilePhaseV1("graph.native-sealed-catalogue",()=>sendProjection(root,executable,policy.argument,Buffer.from(header+"\n"+document),original,control));
 if(answer===undefined)return undefined;
 const catalogue=answer.catalogue as SealedCatalogueResultV1;
 if(validateJsonSchemaSubset(transport.definitions.SealedCatalogueResult,catalogue,transport).length||Boolean(render)!==("document" in catalogue))throw projectionRefusalV1("sealed-schema");
 profileMarkV1("graph.native-sealed-catalogue.served");
 if(render)profileMarkV1("graph.native-catalogue-rendered");
 return catalogue;
}

/** 📝️ Renders the single project already admitted by the original generation reader. */
export async function nativeBuildProjectDocumentV1(root:string,record:unknown,original:ScriptInvocation,control:ResourceLeaseControl):Promise<string|undefined>{
 if(process.env[worker.environment]!=="1")return undefined;
 const answer=await profilePhaseV1("graph.native-project",()=>project(root,{version:1,operation:"single-project",project:record},original,control));
 if(answer===undefined)return undefined;
 if(typeof answer.document!=="string")throw projectionRefusalV1("document-shape");
 profileMarkV1("graph.native-project.served");
 return answer.document;
}

/** 🏷️ Selects the exact name from the graph admitted by the original invocation. */
export async function nativeBuildProjectSelectionV1(root:string,name:string,projects:BuildGraphV1["projects"],original:ScriptInvocation,control:ResourceLeaseControl):Promise<string|null|undefined>{
 if(process.env[worker.projectSelectionEnvironment]!=="1")return undefined;
 const executable=await projectionExecutableV1(root);
 if(executable===undefined)return undefined;
 requireIssuedResourceControlInvocationV1(control,original);
 const {writeJsonStreamV1}=await import("../../🕰️generations/🌊️json-stream/🟨️.mjs");
 const chunks:string[]=[],oversize=refuseBuildV1("invalid","graph.native-selected-project-exceeds-the-finite-request");
 let bytes=0;
 try{
  await writeJsonStreamV1({version:1,operation:"select-project",name,projects},async chunk=>{
   checkResourceLeaseControl(control);
   bytes+=Buffer.byteLength(chunk);
   if(bytes>worker.maximumBytes)throw oversize;
   chunks.push(chunk);
  },{indent:0,signal:control.signal});
 }catch(error){if(error===oversize)return undefined;throw error;}
 const answer=await profilePhaseV1("graph.native-project-selection",()=>sendProjection(root,executable,worker.argument,Buffer.from(chunks.join("")),original,control));
 if(answer===undefined)return undefined;
 if(answer.document!==null&&typeof answer.document!=="string")throw projectionRefusalV1("document-shape");
 profileMarkV1("graph.native-project-selection.served");
 return answer.document;
}


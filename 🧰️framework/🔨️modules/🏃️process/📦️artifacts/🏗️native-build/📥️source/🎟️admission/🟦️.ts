import{rustCompilerExecutionEnvironmentV1}from"../../🕸️units/📦️package/🌱️environment/🟦️.ts";
import {rustCompileEnvironmentReferencesV1} from "../../🕸️units/📦️package/🌱️environment/📖️references/🟦️.ts";
import {dirname,relative,isAbsolute,join,resolve,sep} from "node:path";
import {captureOwnedCommandV1} from "../../../../🎛️owned-execution/🟦️.ts";
import {checkResourceLeaseControl,requireMaterializedPathV1,type ResourceLeaseControl} from "../../../../🔒️leases/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {createRustSourceAnalysisV1,readRustSourceClosureV1,rustEmbeddedCeilingV1,rustSourceCountsV1,rustSourceFileCeilingV1} from "../🟦️.ts";
import {createHash} from "node:crypto";
import {noteScriptProcessActivityV1} from "../../../../🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import {refuseProcessV1} from "../../../../📖️texts/🟦️.ts";
import {concurrentEditV1,isConcurrentEditV1,retryOnConcurrentEditV1} from "../../../../../📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {isRepoErrorV1} from "../../../../🏗️build/🗣️language/🚨️error/🟦️.ts";
import type {CargoCompilationGraphV1,CargoCompilationUnitV1} from "../../🕸️units/🟦️.ts";
import {actualCargoCompilerPlanningPortV1,captureCargoCompilationGraphV1} from "../../🕸️units/📥️capture/🟦️.ts";
import {requireNativeStorageReservationV1,type NativeStorageReservationV1} from "../../💾️storage/🟦️.ts";
import {createPhysicalCargoSourceReaderV1,type CargoSourceReadRequestV1} from "./📖️read/🟦️.ts";
import type {CargoSourceAdmissionWitnessV1} from "../../🧾️receipt/📎️source-witness/🟦️.ts";
import type {CargoAdmittedSourceV1} from "../👁️drift/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
interface CargoSourceLimitsV1 {readonly maxSourceBytes:number;readonly maxSourceFiles:number;readonly maxActiveLines:number}
export interface CargoSourceUnitIdentityV1 {readonly manifest:string;readonly packageName:string;readonly target:string;readonly kind:string}
export interface CargoSourceBoundaryPolicyV1 extends CargoSourceLimitsV1 {
 readonly version:1;
 readonly unitLimits?:readonly (CargoSourceUnitIdentityV1&CargoSourceLimitsV1)[];
}
/** 📐️ Resolves a graph-selected compiler unit's authored ceiling before applying a crate's tighter limits. */
export function effectiveCargoSourceBoundaryV1(policy:CargoSourceBoundaryPolicyV1,boundary:CargoCompilationUnitV1["boundary"],unit?:CargoSourceUnitIdentityV1):CargoSourceBoundaryPolicyV1 {
 const matches=unit&&unit.manifest.split("/").every(part=>part!==""&&part!==".."&&part!==".")?policy.unitLimits?.filter(row=>
  row.manifest===unit.manifest&&row.packageName===unit.packageName&&row.target===unit.target&&row.kind===unit.kind):undefined;
 if(matches&&matches.length>1)throw Error("Ambiguous authored Cargo compiler unit Source boundary");
 const limit=matches?.[0]??policy;
 return {version:1,maxSourceBytes:Math.min(limit.maxSourceBytes,boundary?.maxSourceBytes??Infinity),maxSourceFiles:Math.min(limit.maxSourceFiles,boundary?.maxSourceFiles??Infinity),maxActiveLines:Math.min(limit.maxActiveLines,boundary?.maxActiveLines??Infinity)};
}
/** 📏️ Reports every exhausted count from one observed Cargo Source closure. */
export function cargoSourceBoundaryExcessV1(limits:CargoSourceBoundaryPolicyV1,observed:Readonly<{files:number;bytes:number;lines:number}>):readonly ("files"|"bytes"|"lines")[] {
 const exceeded:("files"|"bytes"|"lines")[]=[];
 if(observed.files>limits.maxSourceFiles)exceeded.push("files");
 if(observed.bytes>limits.maxSourceBytes)exceeded.push("bytes");
 if(observed.lines>limits.maxActiveLines)exceeded.push("lines");
 return exceeded;
}
export const cargoSourceBoundaryWarningRatioV1=0.9;
/** 🌡️ Names every count of one observed Cargo Source closure that has used more than the warning ratio of its limit but is not yet exhausted, so a crate is split before the install refuses it. */
export function cargoSourceBoundaryPressureV1(limits:CargoSourceBoundaryPolicyV1,observed:Readonly<{files:number;bytes:number;lines:number}>,ratio:number=cargoSourceBoundaryWarningRatioV1):readonly Readonly<{count:"files"|"bytes"|"lines";observed:number;limit:number}>[] {
 const rows=[{count:"files" as const,observed:observed.files,limit:limits.maxSourceFiles},{count:"bytes" as const,observed:observed.bytes,limit:limits.maxSourceBytes},{count:"lines" as const,observed:observed.lines,limit:limits.maxActiveLines}];
 return rows.filter(row=>row.observed<=row.limit&&row.observed>row.limit*ratio);
}
/** 📣️ Renders one pressure row as the warning line printed before the install fails. */
export function cargoSourceBoundaryWarningV1(crate:string,row:Readonly<{count:string;observed:number;limit:number}>):string{return `warning: Rust crate ${crate} uses ${row.observed} of ${row.limit} ${row.count} (${Math.round(row.observed*100/row.limit)}%); split it before it exceeds the limit`;}
export interface CargoSourceAdmissionProgressV1 {readonly version:1;readonly phase:"cfg"|"read"|"complete";readonly unit:number;readonly units:number;readonly packageName:string;readonly readOperations:number;readonly files:number;readonly bytes:number}
export type CargoSourceAdmissionRecheckPhaseV1="unit"|"complete";
export type DeferredCargoSourcesV1=Map<string,Readonly<{files:ReadonlyMap<string,boolean>;limits:CargoSourceBoundaryPolicyV1;authored:Readonly<{files:number;bytes:number;lines:number}>}>>;
/** 🧠️ Remembers whole-unit admissions across invocations. Component provenance obtains bodies separately when it needs retained Source witnesses. */
export interface CargoSourceAdmissionMemoV1 {recall(unit:CargoCompilationUnitV1,policy:unknown):Readonly<{inputs:readonly CargoCompilationUnitV1["sourceInputs"][number][];cfg:readonly string[];environment:CargoCompilationUnitV1["compilerEnvironment"]}>|undefined;remember(unit:CargoCompilationUnitV1,policy:unknown,result:Readonly<{inputs:readonly CargoCompilationUnitV1["sourceInputs"][number][];cfg:readonly string[];environment:CargoCompilationUnitV1["compilerEnvironment"];probed:readonly string[];startedMs:number}>):void}
export interface CargoSourceAdmissionPortV1 {prefetch?(units:readonly CargoCompilationUnitV1[],control:ResourceLeaseControl):void;cfg(unit:CargoCompilationUnitV1,control:ResourceLeaseControl):Promise<readonly string[]>;read(path:string,control:ResourceLeaseControl,request:CargoSourceReadRequestV1):Promise<Uint8Array|null>;recheck(control:ResourceLeaseControl,phase:CargoSourceAdmissionRecheckPhaseV1):Promise<void>;warn?(line:string):void}
/** 🧱️ Names the crate whose closure a physical read refused for the remaining budget, so the breach says which crate outgrew its boundary instead of blaming the file that happened to cross it. */
export function sourceBoundaryRefusalV1(error:unknown,crate:string,files:number,bytes:number,limits:Readonly<{maxSourceBytes:number;maxSourceFiles:number}>):unknown{if(!isRepoErrorV1(error))return error;if(error.key==="process.source.read-bytes-exceeded")return refuseProcessV1("breach","source.boundary-exceeded",{crate,files:files+1,maxFiles:limits.maxSourceFiles,bytes:bytes+Number(error.values.observedBytes),maxBytes:limits.maxSourceBytes},{cause:error});if(error.key==="process.source.read-files-exhausted")return refuseProcessV1("breach","source.boundary-exceeded",{crate,files:files+1,maxFiles:limits.maxSourceFiles,bytes,maxBytes:limits.maxSourceBytes},{cause:error});return error;}
/** 🧱️ Names the crate whose embedded data a physical read refused for the remaining embedded ceiling, apart from its source boundary. */
export function embeddedBoundaryRefusalV1(error:unknown,crate:string,files:number,bytes:number):unknown{if(!isRepoErrorV1(error))return error;if(error.key==="process.source.read-bytes-exceeded")return refuseProcessV1("breach","source.embedded-exceeded",{crate,files:files+1,maxFiles:rustEmbeddedCeilingV1.files,bytes:bytes+Number(error.values.observedBytes),maxBytes:rustEmbeddedCeilingV1.bytes},{cause:error});if(error.key==="process.source.read-files-exhausted")return refuseProcessV1("breach","source.embedded-exceeded",{crate,files:files+1,maxFiles:rustEmbeddedCeilingV1.files,bytes,maxBytes:rustEmbeddedCeilingV1.bytes},{cause:error});return error;}
/** 🚦️ Admits at most one durable storage recheck per interval and always settles the completion phase. */
export function storageRecheckGateV1(intervalMilliseconds:number,now:()=>number,recheck:()=>Promise<void>):(phase:CargoSourceAdmissionRecheckPhaseV1)=>Promise<void>{let last:number|undefined;return async phase=>{if(phase!=="complete"&&last!==undefined&&now()-last<intervalMilliseconds)return;await recheck();last=now();};}
/** 🧩️ Adds the feature cfg of one unit to the compiler cfg printed without features and unquotes values, so units that differ only in features share one compiler invocation. The compiler prints its cfg ordered by name and then value; a merge keeps that order.
 * @see https://doc.rust-lang.org/rustc/command-line-arguments.html#--print-print-compiler-information */
export function mergeCargoCfgFeaturesV1(lines:readonly string[],features:readonly string[]):readonly string[]{const all=features.length?[...new Set([...lines,...features.map(feature=>"feature="+JSON.stringify(feature))])]:[...lines],parts=(line:string):[string,string|null]=>{const at=line.indexOf("=");return at<0?[line,null]:[line.slice(0,at),line.slice(at+1)];};if(features.length)all.sort((a,b)=>{const[an,av]=parts(a),[bn,bv]=parts(b);return an<bn?-1:an>bn?1:av===bv?0:av===null?-1:bv===null?1:av<bv?-1:1;});return Object.freeze(all.map(value=>value.replace(/=(".*")$/u,(_,quoted)=>"="+JSON.parse(quoted))));}
const cfgConcurrencyV1=4;
const cfgArguments=(unit:CargoCompilationUnitV1):string[]=>{const args=["--print","cfg",...unit.compilerArguments,...unit.compilerFlags];if(unit.platform!==null)args.push("--target",unit.platform);if(unit.kind==="proc-macro")args.push("--crate-type=proc-macro");if(unit.kind==="test")args.push("--test");return args;};
/** 🔌️ Observes actual compiler cfg and no-follow source bytes without executing a compilation unit. */
export function actualCargoSourceAdmissionPortV1(environment:Readonly<Record<string,string|undefined>>,cwd:string,storage:NativeStorageReservationV1,now:()=>number=()=>performance.now()):CargoSourceAdmissionPortV1{const cfgs=new Map<string,Promise<readonly string[]>>(),start=(key:string,args:readonly string[],control:ResourceLeaseControl)=>{const pending=captureOwnedCommandV1("rustc",args,cwd,{control,env:rustCompilerExecutionEnvironmentV1(environment),output:{maximumBytes:1048576,maximumLines:65536}}).then(text=>Object.freeze(text.trim().split("\n")));cfgs.set(key,pending);pending.catch(()=>{if(cfgs.get(key)===pending)cfgs.delete(key);});return pending;},reader=createPhysicalCargoSourceReaderV1(),gate=storageRecheckGateV1(schema.definitions.storageRecheck.const.intervalMilliseconds,now,()=>storage.recheck());return{async recheck(control,phase){requireNativeStorageReservationV1(storage,control);await reader.sweep(control);await gate(phase);},warn(line){process.stderr.write(line+"\n");},prefetch(units,control){requireNativeStorageReservationV1(storage,control);const wanted=[...new Map(units.map(unit=>{const args=cfgArguments(unit);return[JSON.stringify(args),args] as const;}))];let next=0,active=0;const pump=():void=>{while(active<cfgConcurrencyV1&&next<wanted.length){const[key,args]=wanted[next++]!;if(cfgs.has(key))continue;active++;const settle=():void=>{active--;pump();};start(key,args,control).then(settle,settle);}};pump();},async cfg(unit,control){requireNativeStorageReservationV1(storage,control);const args=cfgArguments(unit),key=JSON.stringify(args);return[...mergeCargoCfgFeaturesV1(await(cfgs.get(key)??start(key,args,control)),unit.features)];},async read(path,control,request){requireNativeStorageReservationV1(storage,control);return reader.read(path,request,control);}};}
/** 📏️ Refuses every selected oversized crate before ordinary Cargo compiler dispatch. Each unit owns its closure: manifest-relative inputs resolve
 * against its manifest directory, and token output it emits as a generator belongs to the crates that expand it.
 * @see ../🟦️.ts */
export function admitCargoSourceBoundariesV1(graph:CargoCompilationGraphV1,workspaceRoot:string,policy:CargoSourceBoundaryPolicyV1,control:ResourceLeaseControl,port:CargoSourceAdmissionPortV1,memo?:CargoSourceAdmissionMemoV1,deferred?:DeferredCargoSourcesV1):Promise<void>{return retryOnConcurrentEditV1("snapshot",()=>admitOnceV1(graph,workspaceRoot,policy,control,port,memo,deferred),{signal:control?.signal});}
async function admitOnceV1(graph:CargoCompilationGraphV1,workspaceRoot:string,policy:CargoSourceBoundaryPolicyV1,control:ResourceLeaseControl,port:CargoSourceAdmissionPortV1,memo?:CargoSourceAdmissionMemoV1,deferred?:DeferredCargoSourcesV1):Promise<void>{
 checkResourceLeaseControl(control);if(validateJsonSchemaSubset(schema,policy).length)throw refuseProcessV1("invalid","source.boundary-policy-invalid");deferred?.clear();
 const units=graph.units.filter(unit=>unit.provenance.kind==="workspace"),byId=new Map(graph.units.map(unit=>[unit.id,unit]));
 const ownsGenerator=(unit:CargoCompilationUnitV1)=>deferred!==undefined&&unit.dependencies.some(edge=>{const producer=byId.get(edge.unit);return producer?.kind==="build-script-run"&&producer.packageId===unit.packageId&&producer.manifest===unit.manifest;});
 const recalled=units.map(unit=>ownsGenerator(unit)?undefined:memo?.recall(unit,policy));port.prefetch?.(units.filter((_,index)=>!recalled[index]),control);let unitIndex=0,readOperations=0,files=0,readBytes=0;const analysis=createRustSourceAnalysisV1(),closures=new Map<string,Readonly<{inputs:CargoCompilationUnitV1["sourceInputs"];environment:CargoCompilationUnitV1["compilerEnvironment"];probed:readonly string[];files:number;bytes:number;lines:number}>>();for(const unit of units){checkResourceLeaseControl(control);unitIndex++;let unitReads=0;const publish=async(phase:CargoSourceAdmissionProgressV1["phase"]):Promise<void>=>{checkResourceLeaseControl(control);const progress:CargoSourceAdmissionProgressV1={version:1,phase,unit:unitIndex,units:units.length,packageName:unit.packageName,readOperations,files,bytes:readBytes};await control.publish({resource:"cargo:source-admission:"+JSON.stringify(progress),mode:"shared",elapsedMs:0});await control.yieldContinuation();checkResourceLeaseControl(control);};await publish("cfg");const startedMs=Date.now(),remembered=recalled[unitIndex-1];if(remembered){unit.sourceInputs=remembered.inputs.map(input=>({...input}));unit.compilerCfg=[...remembered.cfg];unit.compilerEnvironment=remembered.environment;files+=remembered.inputs.length;readBytes+=remembered.inputs.reduce((sum,input)=>sum+input.bytes,0);await publish("complete");continue;}await port.recheck(control,"unit");const limits=effectiveCargoSourceBoundaryV1(policy,unit.boundary,{manifest:relative(workspaceRoot,unit.manifest).split(sep).join("/"),packageName:unit.packageName,target:unit.name,kind:unit.kind}),cfg=await port.cfg(unit,control),distance=relative(resolve(workspaceRoot),unit.manifest),root=distance===".."||distance.startsWith(".."+sep)||isAbsolute(distance)?dirname(unit.manifest):resolve(workspaceRoot),key=JSON.stringify([unit.entry,root,unit.manifest,cfg,unit.support.kind,unit.compilerEnvironment]),generator=ownsGenerator(unit),hit=generator?undefined:closures.get(key);if(hit&&hit.files<=limits.maxSourceFiles&&hit.bytes<=limits.maxSourceBytes&&hit.lines<=limits.maxActiveLines){unit.sourceInputs=hit.inputs.map(input=>({...input}));unit.compilerCfg=[...cfg];unit.compilerEnvironment=hit.environment;files+=hit.inputs.length;readBytes+=hit.bytes;memo?.remember(unit,policy,{inputs:unit.sourceInputs,cfg,environment:unit.compilerEnvironment,probed:hit.probed,startedMs});await publish("complete");continue;}
 const seen=new Map<string,number>(),seenEmbedded=new Map<string,number>(),sourceBytes=new Map<string,Uint8Array>(),probed:string[]=[],generated=new Map<string,boolean>();let exceeded:Error|undefined,used=0,usedEmbedded=0;
 checkResourceLeaseControl(control);const inputs=await readRustSourceClosureV1([unit.entry],root,cfg,async(path,embedded=false)=>{checkResourceLeaseControl(control);probed.push(path);if(unitReads===0)await publish("read");const ledger=embedded?seenEmbedded:seen,previous=ledger.get(path),budget=embedded?{bytes:rustEmbeddedCeilingV1.bytes-usedEmbedded,files:rustEmbeddedCeilingV1.files-seenEmbedded.size}:{bytes:limits.maxSourceBytes-used,files:limits.maxSourceFiles-seen.size};const bytes=await port.read(path,control,{version:1,root,expectedBytes:null,maximumBytes:budget.bytes+(previous??0),remainingFiles:previous===undefined?budget.files:1}).catch(error=>{const refusal=embedded?embeddedBoundaryRefusalV1(error,unit.packageName,seenEmbedded.size-(previous===undefined?0:1),usedEmbedded-(previous??0)):sourceBoundaryRefusalV1(error,unit.packageName,seen.size-(previous===undefined?0:1),used-(previous??0),limits);if(refusal!==error)exceeded=refusal as Error;throw refusal;});checkResourceLeaseControl(control);if(previous!==undefined&&(bytes===null||bytes.byteLength!==previous))throw concurrentEditV1(bytes===null?"vanished":"bytes",path,"Cargo Source changed between two reads of one closure","snapshot");readOperations++;unitReads++;noteScriptProcessActivityV1();if(bytes!==null){if(previous===undefined)files++;readBytes+=bytes.byteLength;if(embedded)usedEmbedded+=bytes.byteLength-(previous??0);else used+=bytes.byteLength-(previous??0);ledger.set(path,bytes.byteLength);sourceBytes.set(path,bytes);if(embedded){if(seenEmbedded.size>rustEmbeddedCeilingV1.files||usedEmbedded>rustEmbeddedCeilingV1.bytes)throw exceeded=refuseProcessV1("breach","source.embedded-exceeded",{crate:unit.packageName,files:seenEmbedded.size,maxFiles:rustEmbeddedCeilingV1.files,bytes:usedEmbedded,maxBytes:rustEmbeddedCeilingV1.bytes});}else if(seen.size>limits.maxSourceFiles||used>limits.maxSourceBytes)throw exceeded=refuseProcessV1("breach","source.boundary-exceeded",{crate:unit.packageName,files:seen.size,maxFiles:limits.maxSourceFiles,bytes:used,maxBytes:limits.maxSourceBytes});}if(unitReads%schema.definitions.readCheckpoint.const===0)await publish("read");return bytes;},{manifestDirectory:dirname(unit.manifest),generated:()=>undefined,compilerGenerated:generator?(path,rustSource)=>generated.set(path,rustSource||generated.get(path)===true):undefined},analysis).catch(error=>{if(control.signal.aborted&&error===control.signal.reason)throw error;throw error===exceeded||isRepoErrorV1(error)||isConcurrentEditV1(error)?error:refuseProcessV1("refused","source.crate-refused",{crate:unit.packageName,reason:error instanceof Error?error.message:String(error)},{cause:error});});if(unit.support.kind==="supported"&&unit.compilerEnvironment!==null){const environment={...unit.compilerEnvironment};for(const input of inputs.filter(input=>input.kind==="source")){const bytes=sourceBytes.get(resolve(root,input.path));if(!bytes)throw refuseProcessV1("missing","source.environment-source-missing",{file:input.path});Object.assign(environment,rustCompileEnvironmentReferencesV1({version:1,source:new TextDecoder().decode(bytes),cfg,environment}));}unit.compilerEnvironment=environment;}unit.sourceInputs=inputs.map(input=>({path:resolve(root,input.path),digest:input.digest,bytes:input.bytes}));unit.compilerCfg=[...cfg];const {embedded:_embedded,...authored}=rustSourceCountsV1(inputs),lines=authored.lines;const accountedFiles=authored.files+generated.size;
 const excess=cargoSourceBoundaryExcessV1(limits,{...authored,files:accountedFiles});
 if(excess.includes("files")||excess.includes("bytes"))throw refuseProcessV1("breach","source.boundary-exceeded",{crate:unit.packageName,files:accountedFiles,maxFiles:limits.maxSourceFiles,bytes:authored.bytes,maxBytes:limits.maxSourceBytes});
 if(excess.includes("lines"))throw refuseProcessV1("breach","source.active-lines-exceeded",{crate:unit.packageName,lines,maxLines:limits.maxActiveLines});
 for(const row of cargoSourceBoundaryPressureV1(limits,{...authored,files:accountedFiles}))port.warn?.(cargoSourceBoundaryWarningV1(unit.packageName,row));
 if(generated.size)deferred!.set(unit.id,{files:generated,limits,authored});
 if(!generator){closures.set(key,{inputs:unit.sourceInputs.map(input=>({...input})),environment:unit.compilerEnvironment,probed,files:seen.size,bytes:used,lines});memo?.remember(unit,policy,{inputs:unit.sourceInputs,cfg,environment:unit.compilerEnvironment,probed,startedMs});}await publish("complete");
 }
 await port.recheck(control,"complete");
}
/** 🧾️ Read-only digest rows from the completed workspace Source admission, with the start of that observation. */
export type AdmittedCargoSourceRosterV1=Readonly<{startedMs:number;inputs:Iterable<CargoAdmittedSourceV1>}>;
/** 📍️ The admitted source roster with the workspace root Cargo reported for that selection. */
export type AdmittedCargoSelectionV1=AdmittedCargoSourceRosterV1&Readonly<{cargoWorkspace:string}>;
const admittedSelectionsV1=new WeakMap<object,Readonly<{cwd:string;manifest:string;control:ResourceLeaseControl}>>();
/** 🪪️ Requires the exact live Cargo selection and its original writer control. */
export function requireAdmittedCargoSelectionV1(selection:AdmittedCargoSelectionV1,cwd:string,manifest:string,control:ResourceLeaseControl):string{const issued=admittedSelectionsV1.get(selection);if(!issued||issued.control!==control||issued.cwd!==resolve(cwd)||issued.manifest!==resolve(manifest))throw Error("Actual admitted Cargo selection and writer control required");checkResourceLeaseControl(control);return selection.cargoWorkspace;}
/** 🧺️ Preserves an issued selection and its ordered source rows without retaining its planning graph. */
export function thinAdmittedCargoSelectionV1(selection:AdmittedCargoSelectionV1,control:ResourceLeaseControl):AdmittedCargoSelectionV1{const issued=admittedSelectionsV1.get(selection);if(!issued||issued.control!==control)throw Error("Actual admitted Cargo selection and writer control required");checkResourceLeaseControl(control);const inputs:CargoAdmittedSourceV1[]=[];for(const {path,digest} of selection.inputs){checkResourceLeaseControl(control);inputs.push(Object.freeze({path,digest}));}checkResourceLeaseControl(control);const thin=Object.freeze({startedMs:selection.startedMs,cargoWorkspace:selection.cargoWorkspace,inputs:Object.freeze(inputs)});admittedSelectionsV1.set(thin,issued);return thin;}
/** 🔒️ Resolves the selected Cargo workspace lock without searching ancestor workspaces. */
export function cargoSelectedWorkspaceLockV1(workspace:string):string{if(!isAbsolute(workspace)||resolve(workspace)!==workspace)throw Error("Absolute selected Cargo workspace required");return join(workspace,"Cargo.lock");}


/** 🎯️ Plans one exact Cargo selection without compiling and admits its Source keyed by the repository root, so every crate a path dependency reaches is
 * admitted whatever directory the selection runs in. Compiler owners outside a build driver (wasm-bindgen engines, the trunk renderer) enter here. */
export async function admitCargoSelectionV1(selection:Readonly<{workspaceRoot:string;cwd:string;args:readonly string[];environment:Readonly<Record<string,string|undefined>>;sourceBoundary:CargoSourceBoundaryPolicyV1;storage:NativeStorageReservationV1;sourceMemo?:CargoSourceAdmissionMemoV1;sourceWitness?:CargoSourceAdmissionWitnessV1;deferred?:DeferredCargoSourcesV1}>,control:ResourceLeaseControl):Promise<AdmittedCargoSelectionV1&Readonly<{graph:CargoCompilationGraphV1}>>{
 requireNativeStorageReservationV1(selection.storage,control);await selection.storage.recheck();const graph=await captureCargoCompilationGraphV1({workspaceRoot:selection.workspaceRoot,cwd:selection.cwd,program:"cargo",prefix:[],args:selection.args,environment:selection.environment,maximumOutputBytes:134217728},control,actualCargoCompilerPlanningPortV1());
 const startedMs=Date.now();
 const port=actualCargoSourceAdmissionPortV1(selection.environment,selection.cwd,selection.storage),witness=selection.sourceWitness;
 const reading:CargoSourceAdmissionPortV1=witness?{...port,async read(path,control,request){
  const bytes=await port.read(path,control,request);
  if(bytes!==null)await witness.remember(path,bytes,control);
  return bytes;
 }}:port;
 await admitCargoSourceBoundariesV1(graph,selection.workspaceRoot,selection.sourceBoundary,control,reading,selection.sourceMemo,selection.deferred);
 if(witness&&selection.sourceMemo){
  const hydrated=new Set<string>(),root=resolve(selection.workspaceRoot);
  for(const unit of graph.units)if(unit.provenance.kind==="workspace")for(const row of unit.sourceInputs){
   if(hydrated.has(row.path))continue;
   hydrated.add(row.path);
   witness.expect(row.path);
   if(!witness.has(row.path,row.digest)){
    const path=relative(root,row.path);
    if(path===".."||path.startsWith(".."+sep)||isAbsolute(path))continue;
    await reading.read(row.path,control,{version:1,root,expectedBytes:null,maximumBytes:rustSourceFileCeilingV1(selection.sourceBoundary.maxSourceBytes),remainingFiles:1});
   }
  }
 }
 const inputs=Object.freeze({*[Symbol.iterator](){for(const unit of graph.units)if(unit.provenance.kind==="workspace")for(const {path,digest} of unit.sourceInputs)yield Object.freeze({path,digest});}});
 const position=selection.args.indexOf("--manifest-path"),manifest=position<0?selection.args.find(arg=>arg.startsWith("--manifest-path="))?.slice(16)??"Cargo.toml":selection.args[position+1];if(!manifest)throw Error("Actual Cargo selection manifest required");const admitted=Object.freeze({startedMs,cargoWorkspace:graph.workspaceRoot,graph,inputs});admittedSelectionsV1.set(admitted,Object.freeze({cwd:resolve(selection.cwd),manifest:resolve(selection.cwd,manifest),control}));return admitted;
}

export type CargoSourceLinesObservationV1 = Readonly<{version:1;unitId:string;fingerprint:string;activeLines:number}>;

type Entry = Readonly<{unit:CargoCompilationUnitV1;observation:CargoSourceLinesObservationV1}>;

const observations = new WeakMap<CargoCompilationGraphV1, ReadonlyMap<string, Entry>>();

const canonical = (value:unknown):unknown => Array.isArray(value) ? value.map(canonical) : value && typeof value === "object" ? Object.fromEntries(Object.entries(value).sort(([a],[b]) => a < b ? -1 : a > b ? 1 : 0).map(([key,item]) => [key,canonical(item)])) : value;

function fingerprint(graph:CargoCompilationGraphV1,unit:CargoCompilationUnitV1):string | undefined {
 if (!graph.units.includes(unit) || unit.provenance.kind !== "workspace" || unit.support.kind !== "supported" || !unit.compiler || !unit.compilerCfg || !unit.configurationDigest || !unit.sourceInputs.length) return;
 const value = {workspaceRoot:graph.workspaceRoot,roots:graph.roots,unit:unit.id,packageId:unit.packageId,packageName:unit.packageName,packageVersion:unit.packageVersion,edition:unit.edition,sourceRoot:unit.sourceRoot,provenance:unit.provenance,manifest:unit.manifest,entry:unit.entry,name:unit.name,kind:unit.kind,operation:unit.operation,platform:unit.platform,roles:unit.roles,features:unit.features,configurationDigest:unit.configurationDigest,planningDigest:unit.planningDigest,compilationDigest:unit.compilationDigest,profileDigest:unit.profileDigest,profileName:unit.profileName,compilerProfile:unit.compilerProfile,dependencies:unit.dependencies,boundary:unit.boundary,compiler:unit.compiler,compilerCfg:unit.compilerCfg,compilerFlags:unit.compilerFlags,compilerArguments:unit.compilerArguments,compilerEnvironment:unit.compilerEnvironment,sourceInputs:unit.sourceInputs};
 return createHash("sha256").update(JSON.stringify(canonical(value))).digest("hex");
}

/** 🔎️ Borrows a still-identical in-memory observation; a live Source recheck remains the consumer’s duty. */
export function cargoSourceLinesV1(graph:CargoCompilationGraphV1,unit:CargoCompilationUnitV1):CargoSourceLinesObservationV1 | undefined {
 const row=observations.get(graph)?.get(unit.id);
 return row?.unit===unit && fingerprint(graph,unit)===row.observation.fingerprint ? row.observation : undefined;
}

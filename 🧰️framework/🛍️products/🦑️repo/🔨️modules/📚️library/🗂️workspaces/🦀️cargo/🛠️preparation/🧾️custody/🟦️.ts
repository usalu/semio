import {bindCapturedPhysicalSourceV1,implementationPinnedV1} from "../../../../🏗️build/📥️inputs/🔏️revision/🟨️.mjs";
import {readNativeCallerAuthorityV1} from "../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import type {PlaygroundSourceCutV1,PlaygroundSourceOverlayV1,RetainedPlaygroundPreparationOverlayV1} from "../../../../🎛️commands/🛠️dev/📸️cut/🟦️.ts";
import type {ScriptInvocation} from "@semio-tech/process/routing";
import type {ResourceLeaseControl} from "@semio-tech/process/leases";
import{requireIssuedResourceControlV1,requireIssuedResourceControlRefinementV1,withRequestedIssuedResourceControlV1,readIssuedScriptProcessEnvelopeV1,scriptProcessEnvironment,scriptResourceProcessEnvironmentV1}from"../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{captureOwnedCommandResultV1,readOwnedCommandEncodingContextV1}from"../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {churnProtocolV1,concurrentEditOfV1,concurrentEditV1,staleImplementationV1} from "../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import { type CargoPreparationControlV1 } from "../🎛️control/🟦️.ts";
import custodySchema from "./🧬️schema/🔣️.json" with { type: "json" };
import {createHash} from "node:crypto";
import {existsSync,lstatSync,readFileSync,readdirSync,writeFileSync} from "node:fs";
import {dirname,isAbsolute,relative,resolve,sep} from "node:path";
import {fileURLToPath} from "node:url";
import {machinePathV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import { refuseWorkspacesV1 } from "../../../📖️texts/🟦️.ts";

export type CargoPreparationInputV1 = Readonly<{path:string;kind:"file"|"directory"|"presence"|"discovery";sha256:string|null;suffix?:string}>;
export type CargoPreparationResolutionV1 = Readonly<{source:string;specifier:string;selected:string}>;
export type CargoPreparationObservationV1 = Readonly<{version:1;root:string;sourceRoot:string;script:string;command:readonly string[];sources:readonly CargoPreparationInputV1[];resolverInputs:readonly CargoPreparationInputV1[];inputs:readonly CargoPreparationInputV1[];outputs:readonly CargoPreparationInputV1[];resolutions:readonly CargoPreparationResolutionV1[]}>;
declare const retainedBridgeBrand:unique symbol;
/** 🔌️ The retained playground overlay custody the cut owner binds once, so preparation custody never imports the cut owner back. */
export type RetainedPlaygroundPreparationOverlayPortV1=Readonly<{require:(invocation:ScriptInvocation,cut:PlaygroundSourceCutV1,overlay:PlaygroundSourceOverlayV1,control:ResourceLeaseControl)=>RetainedPlaygroundPreparationOverlayV1;recheck:(invocation:ScriptInvocation,cut:PlaygroundSourceCutV1,overlay:PlaygroundSourceOverlayV1,control:ResourceLeaseControl)=>Promise<RetainedPlaygroundPreparationOverlayV1>;selection:(invocation:ScriptInvocation,cut:PlaygroundSourceCutV1,overlay:PlaygroundSourceOverlayV1,control:ResourceLeaseControl,selections:readonly Readonly<{manifest:string;packages:readonly string[]}>[])=>void}>;
let overlayPort:RetainedPlaygroundPreparationOverlayPortV1|undefined;
export function bindRetainedPlaygroundPreparationOverlayPortV1(port:RetainedPlaygroundPreparationOverlayPortV1):void{if(overlayPort&&overlayPort!==port&&(overlayPort.require!==port.require||overlayPort.recheck!==port.recheck||overlayPort.selection!==port.selection))throw Error("Retained playground preparation overlay port is already bound");overlayPort=port}
const boundOverlayPortV1=():RetainedPlaygroundPreparationOverlayPortV1=>{if(!overlayPort)throw Error("Retained playground preparation overlay port required");return overlayPort};
/** 🔏️ Delegates to the authority the cut bound. */
export const requireRetainedPlaygroundPreparationOverlayV1:RetainedPlaygroundPreparationOverlayPortV1["require"]=(invocation,cut,overlay,control)=>boundOverlayPortV1().require(invocation,cut,overlay,control);
/** 🔏️ Delegates to the authority the cut bound. */
export const recheckRetainedPlaygroundPreparationOverlayV1:RetainedPlaygroundPreparationOverlayPortV1["recheck"]=(invocation,cut,overlay,control)=>boundOverlayPortV1().recheck(invocation,cut,overlay,control);
export type RetainedCargoPreparationBridgeV1=Readonly<{readonly [retainedBridgeBrand]:true}>;
const retainedBridges=new WeakMap<object,{invocation:ScriptInvocation;cut:PlaygroundSourceCutV1;overlay:PlaygroundSourceOverlayV1;control:ResourceLeaseControl}>();
/** 🔏️ Issues a preparation bridge only for the actual live retained overlay. */
export function createRetainedCargoPreparationBridgeV1(invocation:ScriptInvocation,cut:PlaygroundSourceCutV1,overlay:PlaygroundSourceOverlayV1,control:ResourceLeaseControl):RetainedCargoPreparationBridgeV1 {
 requireRetainedPlaygroundPreparationOverlayV1(invocation,cut,overlay,control);const value=Object.freeze({}) as RetainedCargoPreparationBridgeV1;retainedBridges.set(value,{invocation,cut,overlay,control});return value;
}
function requireRetainedBridgeOwnerV1(bridge:RetainedCargoPreparationBridgeV1,control?:ResourceLeaseControl){
 const owner=retainedBridges.get(bridge);if(!owner)throw Error("Actual retained Cargo preparation bridge required");
 if(control)requireIssuedResourceControlRefinementV1(owner.control,control);
 const facts=requireRetainedPlaygroundPreparationOverlayV1(owner.invocation,owner.cut,owner.overlay,control??owner.control);
 return {owner,facts};
}
function retainedRootV1(bridge:RetainedCargoPreparationBridgeV1,control?:CargoPreparationControlV1):string{return requireRetainedBridgeOwnerV1(bridge,control?.leaseControl).facts.overlayRoot;}

/** 🪪️ Borrows the exact issued preparation bridge and its physical recheck through the held Cargo batch. */
export function requireRetainedCargoPreparationBridgeV1(bridge:RetainedCargoPreparationBridgeV1,control:ResourceLeaseControl){
 const {owner,facts}=requireRetainedBridgeOwnerV1(bridge,control);
 return Object.freeze({...facts,
  recheck:async()=>{await recheckRetainedPlaygroundPreparationOverlayV1(owner.invocation,owner.cut,owner.overlay,control);},
   selection:(selections:readonly Readonly<{manifest:string;packages:readonly string[]}>[])=>boundOverlayPortV1().selection(owner.invocation,owner.cut,owner.overlay,control,selections),
  releaseRecipes:async()=>{const {releaseRetainedCargoRecipeReplayV1}=await import("./📸️replay/🟦️.ts");releaseRetainedCargoRecipeReplayV1(owner.overlay);},
  verifyRecipes:async(recipes:readonly CargoPreparationObservationV1[])=>{
   const {verifyRetainedCargoRecipeReplayV1}=await import("./📸️replay/🟦️.ts");
   await verifyRetainedCargoRecipeReplayV1(owner.invocation,owner.cut,owner.overlay,control,recipes);
  }
 });
}
/** 📨️ Projects the original finite native grant only into the authenticated recipe overlay. */
export function retainedCargoPreparationEnvironmentV1(bridge:RetainedCargoPreparationBridgeV1,control:CargoPreparationControlV1,environment:Readonly<Record<string,string|undefined>>):Record<string,string|undefined>{
 const owner=retainedBridges.get(bridge);if(!owner)throw Error("Actual retained Cargo preparation bridge required");const root=retainedRootV1(bridge,control),facts=requireRetainedPlaygroundPreparationOverlayV1(owner.invocation,owner.cut,owner.overlay,owner.control),original=readIssuedScriptProcessEnvelopeV1(owner.invocation),authority=readNativeCallerAuthorityV1(original.capabilities);if(authority.role!=="build-orchestration"||authority.repositoryRoot!==facts.workspace||authority.originalRoot!==facts.workspace)throw Error("Exact original native preparation authority required");const capabilities={...original.capabilities,workspaceRoot:root,codeRoot:root,sourceRoot:facts.sourceRoot,originalRoot:facts.workspace},projected=readNativeCallerAuthorityV1(capabilities);if(projected.repositoryRoot!==root||projected.originalRoot!==facts.workspace||projected.sourceRoot!==facts.sourceRoot)throw Error("Exact retained native child authority required");return scriptResourceProcessEnvironmentV1(control.leaseControl,scriptProcessEnvironment({...original,capabilities},{...environment,SEMIO_WORKSPACE_ROOT:root}));
}
const custodyControlProtocol=Object.freeze({...custodySchema.$defs.CargoPreparationControlProtocolV1.const});
const digest=(value:string|Buffer):string=>createHash("sha256").update(value).digest("hex");
const ordered=(a:string,b:string):number=>Buffer.compare(Buffer.from(a),Buffer.from(b));
const discoverySuffixPattern=new RegExp(custodySchema.$defs.CargoPreparationInputV1.properties.suffix.pattern,"u");
const validDiscoverySuffix=(suffix:unknown):suffix is string=>typeof suffix==="string"&&discoverySuffixPattern.test(suffix);
function physical(root:string,path:string):void {
 if(root.length>256||path.length>256||!isAbsolute(root))throw Error("Preparation physical path refused");const rootInfo=lstatSync(root);if(!rootInfo.isDirectory()||rootInfo.isSymbolicLink())throw Error("Preparation root must be physical");
 const local=relative(root,path);if(!isAbsolute(path)||isAbsolute(local)||local===".."||local.startsWith(".."+sep))throw Error("Preparation input escapes its repository");
 let current=resolve(root);if(lstatSync(current).isSymbolicLink())throw Error("Preparation root follows a symlink");
 for(const part of local.split(sep).filter(Boolean)){current=resolve(current,part);try{if(lstatSync(current).isSymbolicLink())throw Error("Preparation input follows a symlink");}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return;throw error;}}
}
/** 🏡️ Selects the actual defining repository from the tracked custody owner. */
export function cargoPreparationSourceRootV1():string {return resolve(fileURLToPath(new URL("../../../../../../../../../",import.meta.url)));}
/** 🧭️ Admits a program path under exactly its execution or defining physical root; dependency code (a path with a `node_modules` segment) below the declared machine state directory is admitted under that directory, because an overlay binds its `node_modules` to the dependency generation of the live checkout, which lives there and which a resolver reports by real path. */
export function cargoPreparationProgramRootV1(root:string,sourceRoot:string,path:string):string {
 const below=(base:string):boolean=>{const local=relative(base,path);return!isAbsolute(local)&&local!==".."&&!local.startsWith(".."+sep);},state=machinePathV1(root,".cache"),dependency=!below(root)&&!below(sourceRoot)&&below(state)&&relative(state,path).split(sep).includes("node_modules");
 const selected=below(root)?root:dependency?state:sourceRoot;physical(selected,path);return selected;
}
/** 📷️ Hashes exact bytes, presence, or directory entries selected for discovery. */
export function cargoPreparationInputV1(root:string,path:string,kind:CargoPreparationInputV1["kind"],suffix?:string):CargoPreparationInputV1 {
 if(kind==="discovery"?!validDiscoverySuffix(suffix):suffix!==undefined)throw Error("Invalid preparation discovery suffix");
 const selection=suffix===undefined?{path,kind}:{path,kind,suffix};
 physical(root,path);if(!existsSync(path))return{...selection,sha256:null};const info=lstatSync(path);
 if(kind==="presence")return{path,kind,sha256:digest(JSON.stringify(info.isFile()?"file":info.isDirectory()?"directory":"other"))};
 if(kind==="file"){if(!info.isFile())throw Error("Preparation file is not regular");return{path,kind,sha256:digest(readFileSync(path))};}
 if(!info.isDirectory())throw Error("Preparation directory is not physical");
 const entries=readdirSync(path,{withFileTypes:true}).filter(row=>suffix===undefined||row.isDirectory()||row.isSymbolicLink()||row.name.endsWith(suffix))
  .map(row=>[row.name,row.isDirectory()?"directory":row.isFile()?"file":row.isSymbolicLink()?"symlink":"other"])
  .sort((a,b)=>ordered(a[0]!,b[0]!));
 return{...selection,sha256:digest(JSON.stringify(entries))};
}
/** 🧷️ Snapshots actual caller authority before any awaited physical continuation. */
function cargoPreparationControlSnapshotV1(control:CargoPreparationControlV1):CargoPreparationControlV1 {
 const phase=control?.leaseControl,signal=control?.signal,advance=control?.advance,budget=control?.childBudget,options=control?.childOptions;requireIssuedResourceControlV1(phase);if(signal!==phase.signal||typeof advance!=="function"||typeof budget!=="function"||typeof options!=="function")throw Error("Actual Cargo preparation phase and transport required");return Object.freeze({leaseControl:phase,signal,advance:advance.bind(control),childBudget:budget.bind(control),childOptions:options.bind(control)});
}
export type CargoPreparationProgramContextV1=Readonly<{version:1;kind:"cargo-preparation-program";program:string;operation:"capture-program"|"resolve-program"}>;
/** 🔎️ Admits only bounded declared preparation operation diagnostics before tail truncation. */
export function readCargoPreparationProgramContextV1(text:string):CargoPreparationProgramContextV1|undefined {
 const policy=custodySchema.$defs.CargoPreparationDiagnosticProtocolV1.const,shape=custodySchema.$defs.CargoPreparationProgramContextV1.properties;let start=text.indexOf(policy.marker);
 while(start>=0){try{const row=JSON.parse(text.slice(start+policy.marker.length,start+policy.marker.length+policy.maximumCharacters).split("\n",1)[0]!);if(row&&typeof row==="object"&&Object.keys(row).sort().join(",")==="kind,operation,program,version"&&row.version===shape.version.const&&row.kind===shape.kind.const&&typeof row.program==="string"&&isAbsolute(row.program)&&row.program.length<=shape.program.maxLength&&shape.operation.enum.includes(row.operation))return Object.freeze({...row});}catch{}start=text.indexOf(policy.marker,start+policy.marker.length);}
}
const sourceEditPolicy=custodySchema.$defs.CargoPreparationSourceEditV1.properties;
const implementationEdits=new WeakSet<Error>();
const isSourceEditPath=(path:unknown):path is string=>typeof path==="string"&&path.length<=sourceEditPolicy.path.maxLength
 &&!/[\u0000\r\n]/u.test(path)&&isAbsolute(path)&&resolve(path)===path;
const isSourceEditReason=(reason:unknown):reason is "bytes"|"vanished"=>reason==="bytes"||reason==="vanished";

/** 📡️ Encodes a proved build-layer source edit for the synchronizing child's bounded diagnostics. */
export function cargoPreparationSourceEditDiagnosticV1(error:unknown):string|undefined {
 const edit=concurrentEditOfV1(error);
 if(edit?.rank!==churnProtocolV1().profiles.build.rank-1||!isSourceEditReason(edit.reason)||!isSourceEditPath(edit.path))return;
 return custodySchema.$defs.CargoPreparationDiagnosticProtocolV1.const.sourceEditMarker+JSON.stringify({version:1,reason:edit.reason,path:edit.path,...error instanceof Error&&implementationEdits.has(error)?{implementation:true}:{}});
}

/** 🛰️ Restores only closed source edit data from a failed, unsignalled preparation child. */
export function readCargoPreparationSourceEditV1(result:Readonly<{status:number|null;signal:string|null;stderr:string}>,root:string,sourceRoot:string=cargoPreparationSourceRootV1()):Error|undefined {
 if(result.status===null||!Number.isInteger(result.status)||result.status<1||result.signal!==null)return;
 const {sourceEditMarker:marker,maximumCharacters}=custodySchema.$defs.CargoPreparationDiagnosticProtocolV1.const;
 const localTo=(base:string,path:string):boolean=>{const local=relative(base,path);return !isAbsolute(local)&&local!==".."&&!local.startsWith(".."+sep);};
 for(let start=result.stderr.indexOf(marker);start>=0;start=result.stderr.indexOf(marker,start+marker.length)){
  if(start>0&&result.stderr[start-1]!=="\n")continue;
  const line=result.stderr.slice(start+marker.length,start+marker.length+maximumCharacters).split("\n",1)[0]!;
  let row;try{row=JSON.parse(line);}catch{continue;}
  if(!row||typeof row!=="object")continue;
  const keys=Object.keys(row).sort().join(","),implementation=keys==="implementation,path,reason,version"&&row.implementation===sourceEditPolicy.implementation.const;
  if((keys==="path,reason,version"||implementation)&&row.version===sourceEditPolicy.version.const
     &&isSourceEditReason(row.reason)&&isSourceEditPath(row.path)&&(localTo(root,row.path)||localTo(sourceRoot,row.path))){
   return implementation&&!implementationPinnedV1()?staleImplementationV1("Preparation implementation changed: "+row.path):concurrentEditV1(row.reason,row.path,"Preparation custody changed","build");
  }
 }
}
/** 🧭️ Retains declared caller provenance on the same decoder or deadline failure object. */
function annotateCargoPreparationProgramFailureV1(error:unknown,program:string,operation:string):void {
 if(!(error instanceof Error)||error.name!=="ResourceLoanDeadlineExhausted"&&!readOwnedCommandEncodingContextV1(error.message))return;const policy=custodySchema.$defs.CargoPreparationDiagnosticProtocolV1.const,wire=policy.marker+JSON.stringify({version:1,kind:"cargo-preparation-program",program,operation}),context=readCargoPreparationProgramContextV1(wire);if(!context)return;Object.defineProperty(error,"preparationProgram",{value:context,configurable:true});error.message+="\n"+wire;
}
/** 📡️ Joins one bounded real resolver child under the actual nonrenewable caller phase. */
async function captureCargoPreparationProgramV1(root:string,program:string,operation:"capture-program"|"resolve-program",args:readonly string[],control:CargoPreparationControlV1,input?:string,bridge?:RetainedCargoPreparationBridgeV1):Promise<unknown> {
 const actual=cargoPreparationControlSnapshotV1(control),check=()=>{requireIssuedResourceControlV1(actual.leaseControl);actual.signal.throwIfAborted();},path=bridge?resolve(retainedRootV1(bridge,control),relative(cargoPreparationSourceRootV1(),fileURLToPath(new URL("../📜️script.ts",import.meta.url)))):fileURLToPath(new URL("../📜️script.ts",import.meta.url));if(bridge&&root!==retainedRootV1(bridge,control))throw Error("Exact retained preparation root required");check();await actual.advance({operation:"recipe",path,completedOperations:0});check();const maximum=Math.floor(Math.min(custodyControlProtocol.maximumChildMilliseconds,actual.childBudget(custodyControlProtocol.maximumChildMilliseconds),actual.leaseControl.remainingMilliseconds()??Infinity));if(!Number.isFinite(maximum)||maximum<1)throw Error("Finite original Cargo custody child budget required");
 const result=await withRequestedIssuedResourceControlV1(actual.leaseControl,maximum,async phase=>{check();const options=actual.childOptions({...process.env,SEMIO_WORKSPACE_ROOT:root});check();if(options.signal!==actual.signal||!options.output||typeof options.onProgress!=="function")throw Error("Actual Cargo custody child transport required");return captureOwnedCommandResultV1(process.execPath,[path,operation,...args],root,{control:phase,output:{maximumBytes:Math.min(options.output.maximumBytes,custodyControlProtocol.maximumCaptureBytes),maximumLines:Math.min(options.output.maximumLines,custodyControlProtocol.maximumCaptureLines)},env:scriptResourceProcessEnvironmentV1(phase,bridge?retainedCargoPreparationEnvironmentV1(bridge,actual,{...options.env,SEMIO_WORKSPACE_ROOT:root}):options.env??{}),...(input===undefined?{}:{input:{version:1,text:input}})}).catch(error=>{annotateCargoPreparationProgramFailureV1(error,program,operation);throw error;});});check();await actual.advance({operation:"recipe",path,completedOperations:1});check();if(result.status!==0||result.signal!==null)throw Error(`Preparation program ${operation} failed: ${result.status} ${result.signal}: ${result.stderr}`);return JSON.parse(result.stdout);
}
/** 📚️ Binds selected program imports and resolver inputs through the actual controlled child. */
export async function cargoPreparationProgramSourcesV1(root:string,entry:string,control:CargoPreparationControlV1,bridge?:RetainedCargoPreparationBridgeV1):Promise<Readonly<{sourceRoot:string;sources:readonly CargoPreparationInputV1[];resolverInputs:readonly CargoPreparationInputV1[];inputs:readonly CargoPreparationInputV1[];resolutions:readonly CargoPreparationResolutionV1[]}>> {
 const actual=cargoPreparationControlSnapshotV1(control);physical(root,entry);const value=await captureCargoPreparationProgramV1(root,entry,"capture-program",[root,entry],actual,undefined,bridge),row=admitCargoPreparationObservationV1({...value as object,version:1,root,script:entry,command:["capture-program"],outputs:[]},bridge);return{sourceRoot:row.sourceRoot,sources:row.sources,resolverInputs:row.resolverInputs,inputs:row.inputs,resolutions:row.resolutions};
}


/** 🧾️ Proves the complete selected recipe program against the held cut before executing it. */
export async function assertRetainedCargoPreparationProgramV1(bridge:RetainedCargoPreparationBridgeV1,root:string,entry:string,control:CargoPreparationControlV1,program:Awaited<ReturnType<typeof cargoPreparationProgramSourcesV1>>):Promise<void>{
 const owner=retainedBridges.get(bridge);if(!owner||root!==retainedRootV1(bridge,control))throw Error("Actual retained Cargo preparation bridge required");const {verifyRetainedCargoRecipeReplayV1}=await import("./📸️replay/🟦️.ts");await verifyRetainedCargoRecipeReplayV1(owner.invocation,owner.cut,owner.overlay,owner.control,[{version:1,root,script:entry,command:["capture-program"],...program,outputs:[]}]);retainedRootV1(bridge,control);
}

/** 🧬️ Admits only complete current-format observations from the selected preparation producer. */
export function admitCargoPreparationObservationV1(value:unknown,bridge?:RetainedCargoPreparationBridgeV1):CargoPreparationObservationV1 {
 const row=value as CargoPreparationObservationV1;if(!row||typeof row!=="object"||Object.keys(row).sort().join(",")!=="command,inputs,outputs,resolutions,resolverInputs,root,script,sourceRoot,sources,version"||row.version!==1||![row.root,row.sourceRoot,row.script].every(path=>typeof path==="string"&&isAbsolute(path))||!Array.isArray(row.command)||!row.command.length||row.command.some(value=>typeof value!=="string"||!value))throw Error("Invalid preparation observation");
 for(const [key,inputs] of [["sources",row.sources],["resolverInputs",row.resolverInputs],["inputs",row.inputs],["outputs",row.outputs]] as const){if(!Array.isArray(inputs)||(key==="sources"&&!inputs.length)||inputs.some(input=>!input||Object.keys(input).sort().join(",")!==(input.kind==="discovery"?"kind,path,sha256,suffix":"kind,path,sha256")||(input.kind==="discovery"&&!validDiscoverySuffix(input.suffix))||typeof input.path!=="string"||!isAbsolute(input.path)||!custodySchema.$defs.CargoPreparationInputV1.properties.kind.enum.includes(input.kind)||!(input.sha256===null||typeof input.sha256==="string"&&/^[0-9a-f]{64}$/.test(input.sha256)))||new Set(inputs.map(input=>JSON.stringify([input.path,input.kind,input.suffix]))).size!==inputs.length)throw Error("Invalid preparation inputs");if((key==="sources"||key==="outputs")&&inputs.some(input=>input.kind!=="file"||input.sha256===null))throw Error("Preparation source/output lacks exact file bytes");}
 if(!Array.isArray(row.resolutions)||row.resolutions.some(edge=>!edge||Object.keys(edge).sort().join(",")!=="selected,source,specifier"||![edge.source,edge.selected].every(path=>typeof path==="string"&&isAbsolute(path))||typeof edge.specifier!=="string"||!edge.specifier))throw Error("Invalid preparation program resolutions");
 physical(row.root,row.script);physical(row.sourceRoot,row.sourceRoot);if(bridge?row.sourceRoot!==retainedRootV1(bridge)||row.root!==row.sourceRoot:row.sourceRoot!==cargoPreparationSourceRootV1()&&row.sourceRoot!==row.root)throw Error("Preparation defining root differs from its owner");
 for(const input of row.sources)cargoPreparationProgramRootV1(row.root,row.sourceRoot,input.path);for(const input of row.resolverInputs)physical(row.sourceRoot,input.path);for(const input of [...row.inputs,...row.outputs])physical(row.root,input.path);
 return row;
}
/** 📦️ Partitions every ordered resolution into finite UTF-8 child inputs without dropping edges. */
export function* cargoPreparationResolutionBatchesV1(edges:readonly CargoPreparationResolutionV1[]):Generator<string> {
 const policy=custodySchema.$defs.CargoPreparationResolutionBatchV1.const;let parts:string[]=[],bytes=2;
 for(const edge of edges){const text=JSON.stringify(edge),size=Buffer.byteLength(text);if(size+2>policy.maximumBytes)throw Error("Cargo preparation resolution edge exceeds finite child input");if(parts.length&&(parts.length>=policy.maximumItems||bytes+size+1>policy.maximumBytes)){yield"["+parts.join(",")+"]";parts=[];bytes=2;}bytes+=size+(parts.length?1:0);parts.push(text);}
 if(parts.length)yield"["+parts.join(",")+"]";
}
/** 🔒️ Refuses changed producer source, input presence/bytes/rosters, or published output bytes. */
export async function assertCargoPreparationObservationCurrentV1(value:unknown,control:CargoPreparationControlV1,bridge?:RetainedCargoPreparationBridgeV1):Promise<void> {
 const actual=cargoPreparationControlSnapshotV1(control),row=admitCargoPreparationObservationV1(structuredClone(value),bridge);if(bridge)retainedRootV1(bridge,actual);
 for(const edge of row.resolutions){cargoPreparationProgramRootV1(row.root,row.sourceRoot,edge.source);cargoPreparationProgramRootV1(row.root,row.sourceRoot,edge.selected);}
 let resolved=0;for(const input of cargoPreparationResolutionBatchesV1(row.resolutions)){requireIssuedResourceControlV1(actual.leaseControl);actual.signal.throwIfAborted();const batch=JSON.parse(input)as CargoPreparationResolutionV1[],selected=await captureCargoPreparationProgramV1(row.root,row.script,"resolve-program",[],actual,input,bridge);if(!Array.isArray(selected)||selected.length!==batch.length)throw Error("Invalid current program resolution");for(const[index,edge]of batch.entries())if(selected[index]!==edge.selected)throw refuseWorkspacesV1("failed","cargo.preparation-program-resolution-changed",{source:String(edge.source),specifier:String(edge.specifier)});resolved+=batch.length;}if(resolved!==row.resolutions.length)throw refuseWorkspacesV1("failed","cargo.incomplete-current-program-resolution");
 let completed=0;for(const item of cargoPreparationCurrentInputsV1(row)){requireIssuedResourceControlV1(actual.leaseControl);await actual.advance({operation:"recipe",path:item.input.path,completedOperations:completed++});actual.signal.throwIfAborted();requireIssuedResourceControlV1(actual.leaseControl);assertCargoPreparationInputCurrentV1(row,item);}requireIssuedResourceControlV1(actual.leaseControl);
}
/** 🧰️ Tells whether a program file belongs to the repository tooling that runs recipes (its bytes are the identity of the pinned implementation, so a pinned process neither sees nor refuses their edits) and not to the product tree a recipe prepares.
 * @see ./🧬️schema/🔣️.json */
export function cargoPreparationImplementationOwnedV1(sourceRoot:string,path:string):boolean{
 const local=relative(sourceRoot,path).split(sep).join("/");return !isAbsolute(local)&&!local.startsWith("../")&&custodySchema.$defs.ImplementationRootsV1.const.some((root:string)=>local.startsWith(root));
}
/** 📑️ Selects current byte observations with published outputs superseding prior reads. */
function cargoPreparationCurrentInputsV1(row:CargoPreparationObservationV1):readonly Readonly<{root:string;input:CargoPreparationInputV1}>[] {
 const outputs=new Set(row.outputs.map(input=>input.path));return[...row.sources.map(input=>({root:cargoPreparationProgramRootV1(row.root,row.sourceRoot,input.path),input})),...row.resolverInputs.map(input=>({root:row.sourceRoot,input})),...[...row.inputs.filter(input=>!outputs.has(input.path)),...row.outputs].map(input=>({root:row.root,input}))];
}
function assertCargoPreparationInputCurrentV1(row:CargoPreparationObservationV1,item:Readonly<{root:string;input:CargoPreparationInputV1}>):void {
 const current=cargoPreparationInputV1(item.root,item.input.path,item.input.kind,item.input.suffix).sha256;
 if(current===item.input.sha256)return;
 if(!row.outputs.includes(item.input)){
  if(item.input.kind==="file"&&row.sources.includes(item.input)&&implementationPinnedV1()&&cargoPreparationImplementationOwnedV1(row.sourceRoot,item.input.path))return;
  if(item.input.kind==="file"&&row.sources.includes(item.input)&&current!==null&&bindCapturedPhysicalSourceV1(row.sourceRoot)?.digest(item.input.path)===current)throw staleImplementationV1("Preparation implementation changed: "+item.input.path);
  const edit=concurrentEditV1(current===null?"vanished":"bytes",item.input.path,"Preparation custody changed","build");
  if(row.sources.includes(item.input))implementationEdits.add(edit);
  throw edit;
 }
 throw refuseWorkspacesV1("failed","cargo.preparation-custody-changed",{path:String(item.input.path)});
}
/** 🧮️ Checks producer completion bytes without acquiring resolver subprocess authority. */
function assertCargoPreparationBytesCurrentV1(row:CargoPreparationObservationV1):void {
 for(const item of cargoPreparationCurrentInputsV1(row))assertCargoPreparationInputCurrentV1(row,item);
}
let active:{row:{version:1;root:string;sourceRoot:string;script:string;command:string[]};sources:Map<string,CargoPreparationInputV1>;inputs:Map<string,CargoPreparationInputV1>;outputs:Map<string,CargoPreparationInputV1>}|undefined;
function capture():typeof active {
 if(!process.env.SEMIO_CARGO_PREPARATION_OBSERVATION)return;
 if(!active){const root=process.env.SEMIO_WORKSPACE_ROOT,script=process.env.SEMIO_CARGO_PREPARATION_ACTIVE;if(!root||!script)throw refuseWorkspacesV1("failed","cargo.preparation-observation-lacks-its-producer");active={row:{version:1,root,sourceRoot:cargoPreparationSourceRootV1(),script,command:process.argv.slice(2)},sources:new Map(),inputs:new Map(),outputs:new Map()};for(const path of [script,fileURLToPath(import.meta.url)])active.sources.set(path,cargoPreparationInputV1(cargoPreparationProgramRootV1(root,active.row.sourceRoot,path),path,"file"));}
 return active;
}
/** 🪵️ Binds a production preparation implementation and its pure admission dependencies to current source bytes. */
export function observeCargoPreparationSourceV1(...paths:string[]):void {const state=capture();if(state)for(const path of paths){const input=cargoPreparationInputV1(cargoPreparationProgramRootV1(state.row.root,state.row.sourceRoot,path),path,"file"),previous=state.sources.get(path);if(previous&&previous.sha256!==input.sha256)throw refuseWorkspacesV1("failed","cargo.preparation-source-changed",{path:String(path)});state.sources.set(path,input);}}
/** 📥️ Retains the actual physical read/presence/directory authority of the active preparation operation. */
export function observeCargoPreparationInputV1(path:string,kind:CargoPreparationInputV1["kind"]="file",bytes?:string|Buffer,suffix?:string):void {const state=capture();if(state){physical(state.row.root,path);const input=bytes===undefined?cargoPreparationInputV1(state.row.root,path,kind,suffix):{path,kind,sha256:digest(bytes)},key=JSON.stringify([path,kind,suffix]),previous=state.inputs.get(key);if(bytes!==undefined&&(kind!=="file"||suffix!==undefined))throw refuseWorkspacesV1("failed","cargo.preparation-read-bytes-require-a-file");if(previous&&previous.sha256!==input.sha256&&!state.outputs.has(path))throw refuseWorkspacesV1("failed","cargo.preparation-read-changed",{path:String(path)});state.inputs.set(key,input);}}
/** 📤️ Retains the exact file bytes published by the active preparation operation. */
export function observeCargoPreparationOutputV1(path:string,bytes:string|Buffer):void {const state=capture();if(state){physical(state.row.root,path);state.outputs.set(path,{path,kind:"file",sha256:digest(bytes)});}}
/** 📖️ Reads the custody a finished preparation recipe published at `file`. A recipe that ends without publishing it (its script never calls `completeCargoPreparationObservationV1`) is named with its script and command in both languages, instead of surfacing as a bare missing file of a random run directory.
 * @see ./🧪️tests/🟦️.ts */
export function readCargoPreparationObservationFileV1(file:string,script:string,command:readonly string[]):unknown {
 let text:string;
 try{text=readFileSync(file,"utf8");}
 catch(error){
  if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;
  const recipe=`${script} ${command.join(" ")}`;
  throw refuseWorkspacesV1("invalid","cargo.cargo-preparation-recipe-finished-without-publishing-its",{recipe:String(recipe)});
 }
 return JSON.parse(text);
}
/** 🧾️ Publishes complete operation custody only after all inputs and outputs remain current. */
export function completeCargoPreparationObservationV1():void {
 const state=capture();if(!state)return;const row={...state.row,resolverInputs:[],resolutions:[],sources:[...state.sources.values()],inputs:[...state.inputs.values()],outputs:[...state.outputs.values()]};assertCargoPreparationBytesCurrentV1(admitCargoPreparationObservationV1(row));writeFileSync(process.env.SEMIO_CARGO_PREPARATION_OBSERVATION!,JSON.stringify(row));active=undefined;
}
/** 🔪️ Keeps the head (the `error:` line and first causes) and the tail of a diagnostic within a bounded size so a root cause is never cut off. */
export function boundCargoDiagnosticV1(text:string,head:number=2048,tail:number=2048):string {
 return text.length<=head+tail?text:text.slice(0,head)+"\n[... "+(text.length-head-tail)+" characters omitted ...]\n"+text.slice(-tail);
}

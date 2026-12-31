/** 🧩 Virtual EditionSession integration over a hash-guarded actual source. */
import {readFileSync} from "node:fs";
import {resolve,dirname} from "node:path";
import {createHash} from "node:crypto";
import {plugin} from "bun";
const sessionPath=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition.ts"),bridge=resolve(import.meta.dirname,"native-private-label-session-bridge.ts");
const one=(source:string,before:string,after:string)=>{if(source.split(before).length!==2)throw Error("ifc.label.session-overlay");return source.replace(before,after)};
const request=`  | ({kind:"held-label-hold";revision:string;requestId:string}&HeldLabelTarget)
  | {kind:"held-label-recheck"|"held-label-release";revision:string;requestId:string;token:string}
  | {kind:"held-label-apply";revision:string;requestId:string;token:string;value:string}
`;
const response=`  | ({kind:"held-label-held";revision:string;requestId:string;token:string}&HeldLabelTarget)
  | ({kind:"held-label-checked";revision:string;requestId:string;raw:string;type:"IFCLABEL";unit:"absent";value:string}&HeldLabelTarget)
  | {kind:"held-label-released";revision:string;requestId:string}
  | {kind:"held-label-edited";requestId:string;change:Extract<EditionChange,{kind:"property"}>;state:EditionEditState}
`;
const methods=`
 #heldEpoch:object={};
 #heldControl:IfcIoControl|undefined;
 #heldBridge=createLabelSessionV1({
  generation:()=>this.#heldEpoch,
  invoke:(request,signal)=>this.#request(request as EditionSessionRequest,{...this.#heldControl,signal}),
  record:(command,state)=>{this.#edits.push(command as EditionEdit);this.#state=state as EditionEditState},
  retire:()=>this.#closeWorker(),
 });
 #heldOperation<T>(control:IfcIoControl,resume:boolean,task:(signal:AbortSignal)=>Promise<T>):Promise<T>{
  return this.#ordered(control,async owned=>{
   if(this.#edition!=="IFC2X3")throw Error("ifc.label.edition");
   if(resume)await this.#resume(owned);else if(!this.#worker||!this.#state)throw Error("ifc.label.session-retired");
   this.#heldControl=owned;
   try{return await task(owned.signal??new AbortController().signal)}finally{this.#heldControl=undefined}
  });
 }
 holdPrivateLabelDraftV1(revision:string,target:HeldLabelTarget,control:IfcIoControl){
  const captured={...target};return this.#heldOperation(control,true,signal=>{if(this.#state!.revision!==revision)throw Error("ifc.label.stale");return this.#heldBridge.hold(revision,captured,signal)});
 }
 recheckPrivateLabelDraftV1(handle:object,revision:string,control:IfcIoControl){
  return this.#heldOperation(control,false,signal=>{if(this.#state!.revision!==revision)throw Error("ifc.label.stale");return this.#heldBridge.recheck(handle,revision,signal)});
 }
 applyPrivateLabelDraftV1(handle:object,revision:string,value:string,control:IfcIoControl){
  return this.#heldOperation(control,false,signal=>{if(this.#state!.revision!==revision)throw Error("ifc.label.stale");if(this.#edits.length>=16384)throw Error("IFC edit history limit reached");return this.#heldBridge.apply(handle,revision,value,signal)});
 }
 discardPrivateLabelDraftV1(handle:object,control:IfcIoControl){
  return this.#heldOperation(control,false,signal=>this.#heldBridge.release(handle,this.#state!.revision,signal));
 }
`;
/** 🧷 Build a deterministic virtual source; never writes the real session. */
export function labelSessionOverlayV1(base:string):string {
 if(createHash("sha256").update(base).digest("hex")!=="efd447146022479994569bf9183c2cd864738745b02aa10b9b8dd2070d9206d7")throw Error("ifc.label.session-preimage");
 let s=`import {createLabelSessionV1} from ${JSON.stringify(bridge)};\n`+base;
 s=one(s,"export type EditionRequest =","type HeldLabelTarget=Readonly<{product:bigint;relation:bigint;set:bigint;property:bigint}>;\nexport type EditionRequest =\n"+request);
 s=one(s,"export type EditionMessage =","export type EditionMessage =\n"+response);
 s=one(s,'  "property-eligibility":["property-eligibility"],','  "held-label-hold":["held-label-held"],\n  "held-label-recheck":["held-label-checked"],\n  "held-label-apply":["held-label-edited"],\n  "held-label-release":["held-label-released"],\n  "property-eligibility":["property-eligibility"],');
 s=one(s,'    case "opened":return editionState(data.state)',`    case "held-label-held":return request.kind==="held-label-hold"&&data.requestId===request.requestId&&data.revision===request.revision&&data.product===request.product&&data.relation===request.relation&&data.set===request.set&&data.property===request.property&&typeof data.token==="string";
    case "held-label-checked":return request.kind==="held-label-recheck"&&data.requestId===request.requestId&&data.revision===request.revision&&data.type==="IFCLABEL"&&data.unit==="absent"&&typeof data.raw==="string"&&typeof data.value==="string";
    case "held-label-released":return request.kind==="held-label-release"&&data.requestId===request.requestId&&data.revision===request.revision;
    case "held-label-edited":return request.kind==="held-label-apply"&&data.requestId===request.requestId&&editionState(data.state)&&editionRecord(data.change)&&data.change.kind==="property";
    case "opened":return editionState(data.state)`);
 s=one(s,"  #generation = 0;","  #generation = 0;\n"+methods);
 s=one(s,"    this.#generation++;","    this.#generation++;\n    this.#heldEpoch={};this.#heldBridge.invalidate();");
 return s;
}
export function registerLabelSessionV1(){
 const source=labelSessionOverlayV1(readFileSync(sessionPath,"utf8"));
 plugin({name:"held-label-session-v1",setup(build){build.onLoad({filter:new RegExp("^"+sessionPath.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$")},()=>({contents:source,loader:"ts",resolveDir:dirname(sessionPath)}))}});
}

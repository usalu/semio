import { refuseBuildV1 } from "../📖️texts/🟦️.ts";
import{createHash,randomBytes}from"node:crypto";
import{closeSync,mkdirSync,openSync,readFileSync,readdirSync,renameSync,rmSync,statSync,writeFileSync}from"node:fs";
import{dirname,join}from"node:path";
import{bindCatalogV1,handleTextV1}from"../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import{formatDiskBytesV1}from"../../../../../../🔨️modules/🏃️process/🏗️build/💽️disk/🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{storeGateV1}from"../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import{processIdentityOfV1}from"../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};
import pressure from "./🧯️pressure/🔣️.json" with {type:"json"};

const P=schema.definitions.Policy.const,collectorRole=new RegExp(schema.definitions.CollectorRole.pattern,"u");

/** 🧺️ The declared policy of `repo fleet collect`: the closed classes, the record names, the times, the bounds and the legal state transitions. */
export const FLEET_COLLECT_POLICY_V1=P;
/** 🧺️ The bilingual texts of `repo fleet collect`. */
export const FLEET_COLLECT_TEXTS_V1=bindCatalogV1("fleet-collect",schema.definitions.Messages.const);
/** 🧺️ One class of collection a worker can run; the set is closed. */
export const FLEET_COLLECT_CLASSES_V1=[...P.classes,...P.explicitClasses,P.unreferencedPreviewClass] as const;
export type FleetCollectClassV1=typeof FLEET_COLLECT_CLASSES_V1[number];
export type FleetCollectUnreferencedPreviewV1=Readonly<{objects:number;bytes:number}>;

export const fleetCollectPreviewScopeV1=(classes:readonly string[],dryRun:boolean):boolean=>
 !classes.includes(P.unreferencedPreviewClass)||(classes.length===1&&dryRun);
export type FleetCollectLanguageV1="en"|"de";
/** 🧺️ The state of a request as the requester derives it: requested, picked up, running, done, refused, expired or cancelled. */
export type FleetCollectStateV1="requested"|"picked-up"|"running"|"done"|"refused"|"expired"|"cancelled";
export type FleetCollectRefusalV1=Readonly<{code:string;en:string;de:string}>;
export type FleetCollectRequestV1=Readonly<{version:1;kind:"collect-request";id:string;requester:string;target:string;classes:readonly string[];dryRun:boolean;createdAtMs:number;expiresAtMs:number}>;
export type FleetCollectPickupOwnerV1=Readonly<{version:1;kind:"collect-pickup-owner";id:string;requester:string;origin:string;requestSha256:string;nonce:string;pid:number;startMs:number;observedAtMs:number}>;
export type FleetCollectEnvelopeV1=Readonly<{request:FleetCollectRequestV1;signature:string}>;
export type FleetCollectKeptV1=Readonly<{reason:string;count:number;bytes:number}>;
export type FleetCollectItemV1=Readonly<{path:string;bytes:number;reason:string;ageHours?:number}>;
export type FleetCollectCasLockV1=Readonly<{state:"unknown"}|{state:"observed";pid:number;beatMs:number;role?:string}>;
export type FleetCollectClassRowV1=Readonly<{class:string;state:"done"|"dry-run"|"refused"|"failed"|"cancelled";bytes:number;kept:readonly FleetCollectKeptV1[];items:readonly FleetCollectItemV1[];keptItems?:readonly FleetCollectItemV1[];unreferencedPreview?:FleetCollectUnreferencedPreviewV1;refusal?:FleetCollectRefusalV1;casLock?:FleetCollectCasLockV1}>;

/** 🔒️ Carries only bounded CAS lock observations through the signed failed-class result. */
export class FleetCollectCasBusyV1 extends Error {
 readonly casLock:FleetCollectCasLockV1;
 constructor(holder?:Readonly<{pid:number;beatMs:number;role?:string}>){
  super("CAS collector is busy / CAS-Sammler ist belegt");
  this.casLock=holder&&Number.isSafeInteger(holder.pid)&&holder.pid>0&&holder.pid<=4294967295&&Number.isSafeInteger(holder.beatMs)&&holder.beatMs>=0?Object.freeze({state:"observed",pid:holder.pid,beatMs:holder.beatMs,...typeof holder.role==="string"&&collectorRole.test(holder.role)?{role:holder.role}:{}}):Object.freeze({state:"unknown"});
 }
}
export type FleetCollectResultV1=Readonly<{version:1;kind:"collect-result";id:string;requester:string;origin:string;state:"picked-up"|"running"|"done"|"refused"|"cancelled";dryRun:boolean;startedAtMs:number;updatedAtMs:number;finishedAtMs?:number;durationMs?:number;bytes?:number;progress:Readonly<{done:number;total:number;current:string|null}>;classes:readonly FleetCollectClassRowV1[];refusal?:FleetCollectRefusalV1}>;
export type FleetCollectResultEnvelopeV1=Readonly<{result:FleetCollectResultV1;signature:string}>;
/** 🧺️ What one collector answers: the bytes freed (or, in a dry run, that would be), what it kept and why (grouped by reason, and every kept item with its size and reason), the removed items, or a typed refusal. */
export type FleetCollectClassOutcomeV1=Readonly<{bytes:number;kept?:readonly FleetCollectKeptV1[];keptItems?:readonly FleetCollectItemV1[];items?:readonly FleetCollectItemV1[];unreferencedPreview?:FleetCollectUnreferencedPreviewV1;refusal?:FleetCollectRefusalV1}>;
export type FleetCollectCollectorV1=(request:Readonly<{dryRun:boolean;unattended?:boolean;signal:AbortSignal;report(line:string):void;advance():void}>)=>Promise<FleetCollectClassOutcomeV1>;

/** 🧺️ The fleet store as the two sides use it: the origins, the files of one origin, one file's text, an atomic write and a removal. Tests replace it with a memory store. */
export type FleetCollectIoV1=Readonly<{origins():readonly string[];files(origin:string):readonly string[];read(origin:string,name:string):string|undefined;present(origin:string,name:string):boolean|undefined;write(origin:string,name:string,text:string):void;writeNew?(origin:string,name:string,text:string):boolean;remove(origin:string,name:string):void}>;
/** 🧺️ Signing and verification of documents with the fleet identity, as `signFleetDocumentV1` and `verifyFleetDocumentV1` do; `undefined` when the store has no usable registration for the origin yet, so that nothing is known against which the signature could be refused. */
export type FleetCollectSigningV1=Readonly<{sign(role:string,label:string,text:string):Readonly<{origin:string;signature:string}>|undefined;verify(origin:string,role:string,label:string,text:string,signature:string):Promise<boolean|undefined>}>;

/** 🧺️ The files of the fleet store below `<store>/v1/origins/<origin>/`, written atomically; a missing store answers nothing, and a store that did not pass `storeGateV1` is read as empty and refuses a write or a removal with the reason in both languages (settle the gate first). */
export function fleetCollectFilesV1(store:string):FleetCollectIoV1{
 const base=(origin:string,name:string="")=>join(store,"v1","origins",origin,name),open=():boolean=>storeGateV1.open(store),refuse=():never=>{const skipped=storeGateV1.skip(store);throw Error(skipped===undefined?"the shared fleet store was skipped / der gemeinsame Flottenspeicher wurde übersprungen":`${skipped.en} / ${skipped.de}`);};
 return Object.freeze({
  origins:()=>{if(!open())return[];try{return readdirSync(join(store,"v1","origins")).sort();}catch{return[];}},
  files:origin=>{if(!open())return[];try{return readdirSync(base(origin)).sort();}catch{return[];}},
  read:(origin,name)=>{if(!open())return undefined;try{if(statSync(base(origin,name)).size>P.maximumRecordBytes)return undefined;return readFileSync(base(origin,name),"utf8");}catch{return undefined;}},
  present:(origin,name)=>{
   if(!open())return undefined;
   try{statSync(base(origin,name));return true;}catch(error){
    if((error as NodeJS.ErrnoException).code!=="ENOENT")return undefined;
    try{return statSync(base(origin)).isDirectory()?false:undefined;}catch{return undefined;}
   }
  },
  write:(origin,name,text)=>{if(!open())refuse();const file=base(origin,name),temporary=`${file}.${process.pid}.tmp`;mkdirSync(dirname(file),{recursive:true});try{writeFileSync(temporary,text);renameSync(temporary,file);}finally{rmSync(temporary,{force:true});}},
  writeNew:(origin,name,text)=>{if(!open())refuse();const file=base(origin,name);mkdirSync(dirname(file),{recursive:true});let fd:number;try{fd=openSync(file,"wx",0o600);}catch(error){if((error as NodeJS.ErrnoException).code==="EEXIST")return false;throw error;}try{writeFileSync(fd,text);}finally{closeSync(fd);}return true;},
  remove:(origin,name)=>{if(!open())refuse();rmSync(base(origin,name),{force:true});},
 });
}

/** 💬️ One text in one language. */
export const fleetCollectTextV1=(language:FleetCollectLanguageV1,key:string,values:Readonly<Record<string,string|number>>={}):string=>handleTextV1(FLEET_COLLECT_TEXTS_V1,key,language,values);
/** 🌍️ One text in both languages, `<en> / <de>`. */
export const fleetCollectBothV1=(key:string,values:Readonly<Record<string,string|number>>={}):string=>`${fleetCollectTextV1("en",key,values)} / ${fleetCollectTextV1("de",key,values)}`;
/** 🚨️ A typed refusal with both texts (`refusal.<code>`). */
export const fleetCollectRefusalV1=(code:string,values:Readonly<Record<string,string|number>>={}):FleetCollectRefusalV1=>({code,en:fleetCollectTextV1("en",`refusal.${code}`,values),de:fleetCollectTextV1("de",`refusal.${code}`,values)});

/** 🛂️ Validates a value against a definition of the schema and names the first problem; nothing is thrown. */
export function fleetCollectProblemV1(definition:"PickupOwner"|"PickupOwnerEnvelope"|"Request"|"Envelope"|"Result"|"ResultEnvelope"|"Withdrawal"|"WithdrawalEnvelope"|"PressureRun",value:unknown):string|undefined{
 const errors=validateJsonSchemaSubset({$ref:`#/definitions/${definition}`},value,schema as never);
 return errors.length===0?undefined:String(typeof errors[0]==="string"?errors[0]:(errors[0] as{message?:string}).message??JSON.stringify(errors[0]));
}

const canonical=(value:unknown):string=>value===null||typeof value!=="object"?JSON.stringify(value):Array.isArray(value)?`[${value.map(canonical).join(",")}]`:`{${Object.keys(value).sort().filter(key=>(value as Record<string,unknown>)[key]!==undefined).map(key=>`${JSON.stringify(key)}:${canonical((value as Record<string,unknown>)[key])}`).join(",")}}`;
/** 🖋️ The text a document is signed over: its keys sorted, nothing else. */
export const fleetCollectSignedTextV1=(document:FleetCollectRequestV1|FleetCollectResultV1):string=>canonical(document);

/** 📍️ The file names of the records: a request lives in the requester's origin directory, the result and the last result in the target's. */
export const fleetCollectNamesV1=Object.freeze({request:(id:string)=>`${P.requestPrefix}${id}${P.suffix}`,result:(id:string)=>`${P.resultPrefix}${id}${P.suffix}`,withdrawal:(id:string)=>`${P.withdrawalPrefix}${id}${P.suffix}`,last:P.lastName});

/** 🔀️ Whether a worker may publish `to` after `from` (`none` before its first record): picked-up or refused first, running until done or cancelled, nothing after a final state. */
export const fleetCollectTransitionV1=(from:"none"|FleetCollectResultV1["state"],to:FleetCollectResultV1["state"]):boolean=>((P.transitions as Readonly<Record<string,readonly string[]>>)[from]??[]).includes(to);

/** 🔀️ The state of a request: a final result says it; no result is `requested` until the request expires; a result that is only picked up or running and has not been updated for `stallMilliseconds` is `expired` (the worker died or hangs). Pure.
 * @see ./🧪️tests/🟦️.ts */
export function fleetCollectStateV1(input:Readonly<{expiresAtMs:number;nowMs:number;result?:Readonly<{state:FleetCollectResultV1["state"];updatedAtMs:number}>}>):FleetCollectStateV1{
 const result=input.result;
 if(result===undefined)return input.nowMs>=input.expiresAtMs?"expired":"requested";
 if(result.state==="done"||result.state==="refused"||result.state==="cancelled")return result.state;
 return input.nowMs-result.updatedAtMs>=P.stallMilliseconds?"expired":result.state;
}

/** 🆕️ A request record for one worker: a fresh id, the classes (checked against the closed set), the expiry (default `expiryMilliseconds`, at most `maximumExpiryMilliseconds`). Throws a bilingual refusal for a class outside the set. */
export function createFleetCollectRequestV1(input:Readonly<{requester:string;target:string;classes:readonly string[];dryRun:boolean;nowMs:number;id?:string;expiryMilliseconds?:number}>):FleetCollectRequestV1{
 for(const name of input.classes)if(!(FLEET_COLLECT_CLASSES_V1 as readonly string[]).includes(name))throw Error(fleetCollectBothV1("error.class",{class:name,list:FLEET_COLLECT_CLASSES_V1.join(", ")}));
 if(!fleetCollectPreviewScopeV1(input.classes,input.dryRun))throw Error(fleetCollectBothV1("error.unreferenced-preview"));
 const expiry=Math.min(input.expiryMilliseconds??P.expiryMilliseconds,P.maximumExpiryMilliseconds);
 return Object.freeze({version:1,kind:"collect-request",id:input.id??randomBytes(8).toString("hex").slice(0,P.idLength),requester:input.requester,target:input.target,classes:Object.freeze([...new Set(input.classes)]),dryRun:input.dryRun,createdAtMs:input.nowMs,expiresAtMs:input.nowMs+expiry});
}

/** 📤️ Signs a request with the `submit` role key and writes it into the requester's own origin directory; removes the requester's own requests older than a day first. Returns the request or throws when this machine has no identity. */
export function writeFleetCollectRequestV1(io:FleetCollectIoV1,signing:FleetCollectSigningV1,request:FleetCollectRequestV1,nowMs:number):FleetCollectRequestV1{
 for(const name of io.files(request.requester))if(name.startsWith(P.requestPrefix)){
  try{const old=(JSON.parse(io.read(request.requester,name)??"{}") as{request?:{createdAtMs?:number}}).request?.createdAtMs;if(typeof old==="number"&&nowMs-old>=P.keepRequestsMilliseconds)io.remove(request.requester,name);}catch{}
 }
 const proof=signing.sign(P.requestRole,P.requestLabel,fleetCollectSignedTextV1(request));
 if(proof===undefined)throw Error(fleetCollectBothV1("error.identity"));
 const envelope:FleetCollectEnvelopeV1={request,signature:proof.signature},problem=fleetCollectProblemV1("Envelope",envelope);
 if(problem!==undefined)throw Error(problem);
 io.write(request.requester,fleetCollectNamesV1.request(request.id),JSON.stringify(envelope));
 return request;
}

/** 📥️ Reads and verifies the result of one request from the target's origin directory; `undefined` when there is none, it is not a closed record, does not belong to the request or its signature does not verify. */
export async function readFleetCollectResultV1(io:FleetCollectIoV1,signing:FleetCollectSigningV1,request:Readonly<{id:string;requester:string;target:string}>):Promise<FleetCollectResultV1|undefined>{
 const text=io.read(request.target,fleetCollectNamesV1.result(request.id));
 if(text===undefined)return undefined;
 try{
  const envelope=JSON.parse(text) as unknown;
  if(fleetCollectProblemV1("ResultEnvelope",envelope)!==undefined)return undefined;
  const{result,signature}=envelope as FleetCollectResultEnvelopeV1;
  if(result.id!==request.id||result.requester!==request.requester||result.origin!==request.target)return undefined;
  return await signing.verify(request.target,P.resultRole,P.resultLabel,fleetCollectSignedTextV1(result),signature)?result:undefined;
 }catch{return undefined;}
}

/** 🔎️ The request of this requester with this id as its own origin directory holds it (the envelope is trusted: it is the requester's own file). */
export function readFleetCollectRequestV1(io:FleetCollectIoV1,requester:string,id:string):FleetCollectRequestV1|undefined{
 try{const envelope=JSON.parse(io.read(requester,fleetCollectNamesV1.request(id))??"") as unknown;return fleetCollectProblemV1("Envelope",envelope)===undefined?(envelope as FleetCollectEnvelopeV1).request:undefined;}catch{return undefined;}
}

type FleetCollectWithdrawalV1=Readonly<{version:1;kind:"collect-withdrawal";id:string;requester:string;target:string;resultSha256:string;atMs:number}>;
type FleetCollectWithdrawalEnvelopeV1=Readonly<{withdrawal:FleetCollectWithdrawalV1;request:FleetCollectEnvelopeV1;signature:string}>;

/** 🧾️ Reads a signed withdrawal and its original signed request without claiming worker termination. */
export async function readFleetCollectWithdrawalV1(io:FleetCollectIoV1,signing:FleetCollectSigningV1,requester:string,id:string):Promise<FleetCollectWithdrawalEnvelopeV1|undefined>{
 if(!/^[a-z][a-z0-9-]{0,63}$/u.test(requester)||!new RegExp(`^[a-z0-9]{${P.idLength}}$`,"u").test(id))return undefined;
 try{const value=JSON.parse(io.read(requester,fleetCollectNamesV1.withdrawal(id))??"") as FleetCollectWithdrawalEnvelopeV1;if(fleetCollectProblemV1("WithdrawalEnvelope",value)!==undefined)return undefined;const{withdrawal,request,signature}=value,r=request.request;if(withdrawal.id!==id||withdrawal.requester!==requester||r.id!==id||r.requester!==requester||r.target!==withdrawal.target||r.dryRun!==true)return undefined;if(!await signing.verify(requester,P.requestRole,P.requestLabel,fleetCollectSignedTextV1(r),request.signature)||!await signing.verify(requester,P.requestRole,P.withdrawalLabel,canonical(withdrawal),signature))return undefined;return value;}catch{return undefined;}
}

/** 🛑️ Withdraws only an owned dry-run request bound to the exact verified live worker receipt. */
export async function withdrawFleetCollectDryRunV1(input:Readonly<{io:FleetCollectIoV1;signing:FleetCollectSigningV1;requester:string;id:string;resultSha256:string;now?:()=>number}>):Promise<Readonly<{outcome:"withdrawn";withdrawal:FleetCollectWithdrawalV1}>>{
 const{io,signing,requester,id,resultSha256}=input;if(!/^[a-z][a-z0-9-]{0,63}$/u.test(requester)||!new RegExp(`^[a-z0-9]{${P.idLength}}$`,"u").test(id)||!/^[a-f0-9]{64}$/u.test(resultSha256))throw refuseBuildV1("invalid","fleet-collect.exact-owned-dry-run-request-and-fresh");
 const requestName=fleetCollectNamesV1.request(id),withdrawalName=fleetCollectNamesV1.withdrawal(id),requestText=io.read(requester,requestName),priorText=io.read(requester,withdrawalName);
 if(requestText===undefined)throw refuseBuildV1("invalid","fleet-collect.exact-owned-dry-run-request-required");
 let envelope:FleetCollectEnvelopeV1;try{envelope=JSON.parse(requestText) as FleetCollectEnvelopeV1;}catch{throw refuseBuildV1("invalid","fleet-collect.signed-dry-run-request-required");}
 if(fleetCollectProblemV1("Envelope",envelope)!==undefined||envelope.request.id!==id||envelope.request.requester!==requester||envelope.request.dryRun!==true||!await signing.verify(requester,P.requestRole,P.requestLabel,fleetCollectSignedTextV1(envelope.request),envelope.signature))throw refuseBuildV1("invalid","fleet-collect.signed-owned-dry-run-request-required");
 if(priorText!==undefined){const prior=await readFleetCollectWithdrawalV1(io,signing,requester,id);if(prior===undefined||canonical(prior.request)!==canonical(envelope)||io.read(requester,withdrawalName)!==priorText)throw refuseBuildV1("invalid","fleet-collect.original-signed-withdrawal-intent-required");}
 const request=envelope.request,resultName=fleetCollectNamesV1.result(id),resultText=io.read(request.target,resultName);if(resultText===undefined||createHash("sha256").update(resultText).digest("hex")!==resultSha256)throw refuseBuildV1("invalid","fleet-collect.exact-signed-running-worker-receipt-required");
 let resultEnvelope:FleetCollectResultEnvelopeV1;try{resultEnvelope=JSON.parse(resultText) as FleetCollectResultEnvelopeV1;}catch{throw refuseBuildV1("invalid","fleet-collect.signed-worker-receipt-required");}
 const result=resultEnvelope.result;if(fleetCollectProblemV1("ResultEnvelope",resultEnvelope)!==undefined||result.id!==id||result.requester!==requester||result.origin!==request.target||result.dryRun!==true||!(result.state==="picked-up"||result.state==="running")||!await signing.verify(request.target,P.resultRole,P.resultLabel,fleetCollectSignedTextV1(result),resultEnvelope.signature))throw refuseBuildV1("invalid","fleet-collect.signed-running-dry-run-receipt-required");
 const withdrawal:FleetCollectWithdrawalV1={version:1,kind:"collect-withdrawal",id,requester,target:request.target,resultSha256,atMs:(input.now??Date.now)()},proof=signing.sign(P.requestRole,P.withdrawalLabel,canonical(withdrawal));if(fleetCollectProblemV1("Withdrawal",withdrawal)!==undefined||proof===undefined||proof.origin!==requester)throw refuseBuildV1("invalid","fleet-collect.signed-withdrawal-authority-required");
 const tombstone=JSON.stringify({withdrawal,request:envelope,signature:proof.signature});if(fleetCollectProblemV1("WithdrawalEnvelope",JSON.parse(tombstone))!==undefined||io.read(requester,requestName)!==requestText||io.read(requester,withdrawalName)!==priorText||io.read(request.target,resultName)!==resultText)throw refuseBuildV1("failed","fleet-collect.original-request-or-receipt-changed-before-withdrawal");
 io.write(requester,withdrawalName,tombstone);if(io.read(requester,withdrawalName)!==tombstone||io.read(requester,requestName)!==requestText||io.read(request.target,resultName)!==resultText)throw refuseBuildV1("failed","fleet-collect.original-request-or-receipt-changed-while-recording");io.remove(requester,requestName);return{outcome:"withdrawn",withdrawal};
}

/** 🧺️ What a worker needs to answer requests: its origin and the fleet store, the clock, signing, whether it is busy with something else (text, or `null`), its collectors by class and a line reporter. `cancelled` says a request was withdrawn. */
export type FleetCollectWorkerPortsV1=Readonly<{origin:string;io:FleetCollectIoV1;signing:FleetCollectSigningV1;now():number;busy():string|null;draining?():boolean;collectors:Readonly<Partial<Record<string,FleetCollectCollectorV1>>>;report(line:string):void;signal?:AbortSignal;ownerIdentity?:()=>Readonly<{pid:number;startMs:number}>|undefined;pressure?():Readonly<{freeBytes:number;floorBytes:number;stepBytes:number}>|null;pressureRecord?:Readonly<{read():FleetCollectPressureRunV1|undefined;write(run:FleetCollectPressureRunV1):void}>}>;
export type FleetCollectWorkerStateV1={handled:Set<string>;waiting:Map<string,number>;running:string|null;lastPickupAt:number|undefined;lastPressure:FleetCollectPressureRunV1|undefined};
export const createFleetCollectWorkerStateV1=():FleetCollectWorkerStateV1=>({handled:new Set<string>(),waiting:new Map<string,number>(),running:null,lastPickupAt:undefined,lastPressure:undefined});

/** ✂️ A failure text within the bound of a signed refusal: its head names the collector, its end the reason. */
const failureText=(message:string):string=>message.length<=500?message:message.slice(0,80)+" … "+message.slice(-417);
const fitItem=(item:FleetCollectItemV1):FleetCollectItemV1=>({path:item.path.slice(0,300),bytes:Math.max(0,Math.floor(item.bytes)),reason:item.reason.slice(0,60),...item.ageHours===undefined?{}:{ageHours:Math.max(0,Math.floor(item.ageHours))}});

function publish(ports:FleetCollectWorkerPortsV1,last:{state:"none"|FleetCollectResultV1["state"]},result:FleetCollectResultV1):void{
 if(!fleetCollectTransitionV1(last.state,result.state))throw refuseBuildV1("failed","fleet-collect.collect-transition-to",{state:String(last.state),state2:String(result.state)});
 const problem=fleetCollectProblemV1("Result",result),proof=ports.signing.sign(P.resultRole,P.resultLabel,fleetCollectSignedTextV1(result));
 if(problem!==undefined||proof===undefined)throw Error(problem??fleetCollectBothV1("error.identity"));
 const text=JSON.stringify({result,signature:proof.signature});
 ports.io.write(ports.origin,fleetCollectNamesV1.result(result.id),text);last.state=result.state;
 if(result.state==="done"||result.state==="refused"||result.state==="cancelled"){
  ports.io.write(ports.origin,fleetCollectNamesV1.last,text);
  const mine=ports.io.files(ports.origin).filter(name=>name.startsWith(P.resultPrefix));
  const dated=mine.map(name=>{try{return{name,at:(JSON.parse(ports.io.read(ports.origin,name)??"{}") as{result?:{startedAtMs?:number}}).result?.startedAtMs??0};}catch{return{name,at:0};}}).sort((first,second)=>second.at-first.at);
  for(const old of dated.slice(P.keepResults))ports.io.remove(ports.origin,old.name);
 }
}

/** 🏃️ Runs one verified request on this worker with its own collectors: the classes in the order asked, each in its own try (a failing class is reported and the next runs), progress published after every class, withdrawal of the request (its file gone) or the signal ends it as `cancelled` with what was done. The request names classes only; a class this worker does not know is refused with a typed reason and the others still run.
 * @see ./🧪️tests/🟦️.ts */
export async function runFleetCollectRequestV1(ports:FleetCollectWorkerPortsV1,request:FleetCollectRequestV1,last:{state:"none"|FleetCollectResultV1["state"]}={state:"none"},unattended=false):Promise<FleetCollectResultV1>{
 if(!fleetCollectPreviewScopeV1(request.classes,request.dryRun))throw Error(fleetCollectBothV1("error.unreferenced-preview"));
 const startedAtMs=ports.now(),rows:FleetCollectClassRowV1[]=[],known=request.classes.filter(name=>ports.collectors[name]!==undefined),total=request.classes.length;
 const base={version:1 as const,kind:"collect-result" as const,id:request.id,requester:request.requester,origin:ports.origin,dryRun:request.dryRun,startedAtMs};
 const result=(state:FleetCollectResultV1["state"],current:string|null,extra:Partial<FleetCollectResultV1>={}):FleetCollectResultV1=>({...base,state,updatedAtMs:ports.now(),progress:{done:rows.length,total,current},classes:[...rows],...extra});
 const withdrawn=():boolean=>ports.signal?.aborted===true||request.requester!==ports.origin&&ports.io.present(request.requester,fleetCollectNamesV1.request(request.id))===false;
 publish(ports,last,result("picked-up",null));
 const controller=new AbortController(),abort=():void=>controller.abort();ports.signal?.addEventListener("abort",abort,{once:true});
 const checkWithdrawal=():void=>{if(withdrawn())abort();};
 let running:string|null=null,lastReport=ports.now();
 const beat=():void=>{
  checkWithdrawal();
  if(running===null||controller.signal.aborted)return;
  const at=ports.now();
  if(at-lastReport<P.pollMilliseconds)return;
  publish(ports,last,result("running",running));
  lastReport=at;
 };
 const watch=setInterval(beat,P.waitPollMilliseconds);watch.unref?.();
 try{
  for(const name of request.classes){
   const collector=ports.collectors[name];
   if(collector===undefined){rows.push({class:name,state:"refused",bytes:0,kept:[],items:[],refusal:fleetCollectRefusalV1("unknown-class",{class:name,list:FLEET_COLLECT_CLASSES_V1.join(", ")})});continue;}
   if(withdrawn()){publish(ports,last,result("cancelled",null,{finishedAtMs:ports.now(),durationMs:ports.now()-startedAtMs}));return result("cancelled",null);}
   publish(ports,last,result("running",name));
   running=name;lastReport=ports.now();
   const advance=beat;
   try{
    const outcome=await collector({dryRun:request.dryRun,...unattended?{unattended}:{},signal:controller.signal,report:ports.report,advance});
    checkWithdrawal();controller.signal.throwIfAborted();
    rows.push({class:name,state:outcome.refusal!==undefined?"refused":request.dryRun?"dry-run":"done",bytes:outcome.refusal!==undefined?0:Math.max(0,Math.floor(outcome.bytes)),kept:(outcome.kept??[]).slice(0,P.maximumKept),items:(outcome.items??[]).slice(0,P.maximumListed).map(fitItem),...outcome.keptItems===undefined?{}:{keptItems:outcome.keptItems.slice(0,P.maximumKeptItems).map(fitItem)},...outcome.refusal===undefined?{}:{refusal:outcome.refusal},...outcome.unreferencedPreview===undefined?{}:{unreferencedPreview:outcome.unreferencedPreview}});
   }catch(error){
    const cancelled=controller.signal.aborted;
    rows.push({class:name,state:cancelled?"cancelled":"failed",bytes:0,kept:[],items:[],...cancelled?{}:{refusal:fleetCollectRefusalV1("failed",{class:name,message:failureText(String((error as Error)?.message??error))}),...(name==="content-store"||name===P.unreferencedPreviewClass)&&error instanceof FleetCollectCasBusyV1?{casLock:error.casLock}:{}}});
    if(cancelled)break;
   }finally{running=null;}
  }
 }finally{clearInterval(watch);ports.signal?.removeEventListener("abort",abort);}
 const finished=ports.now(),bytes=rows.reduce((sum,row)=>sum+(row.state==="done"||row.state==="dry-run"?row.bytes:0),0);
 const final=known.length===0?result("refused",null,{finishedAtMs:finished,durationMs:finished-startedAtMs,bytes:0,...rows[0]?.refusal===undefined?{}:{refusal:rows[0].refusal}}):result(controller.signal.aborted?"cancelled":"done",null,{finishedAtMs:finished,durationMs:finished-startedAtMs,bytes});
 publish(ports,last,{...final,progress:{done:rows.length,total,current:null}});
 return final;
}

/** 🪪️ Signed pickup evidence reports only an OS-observed process identity; it is not a lease, liveness proof or terminal result. */
export async function readFleetCollectPickupOwnersV1(io:FleetCollectIoV1,signing:FleetCollectSigningV1,request:FleetCollectRequestV1):Promise<Readonly<{state:"unknown"|"observed"|"ambiguous"|"unverified";owners:readonly FleetCollectPickupOwnerV1[]}>>{
 const prefix=`${P.ownerPrefix}${request.id}-`,names=io.files(request.target).filter(name=>name.startsWith(prefix)&&name.endsWith(P.suffix));
 if(names.length===0)return{state:"unknown",owners:[]};if(names.length>32)return{state:"ambiguous",owners:[]};
 const digest=createHash("sha256").update(fleetCollectSignedTextV1(request)).digest("hex"),owners:FleetCollectPickupOwnerV1[]=[];
 for(const name of names){try{const envelope=JSON.parse(io.read(request.target,name)??"") as {owner:FleetCollectPickupOwnerV1;signature:string};if(fleetCollectProblemV1("PickupOwnerEnvelope",envelope)!==undefined)return{state:"unverified",owners};const o=envelope.owner;if(o.id!==request.id||o.requester!==request.requester||o.origin!==request.target||o.requestSha256!==digest||name!==`${prefix}${o.nonce}${P.suffix}`||!await signing.verify(request.target,P.resultRole,P.ownerLabel,canonical(o),envelope.signature))return{state:"unverified",owners};owners.push(o);}catch{return{state:"unverified",owners};}}
 return{state:owners.length>1?"ambiguous":"observed",owners};
}
function observePickupOwnerV1(ports:FleetCollectWorkerPortsV1,request:FleetCollectRequestV1):void{
 try{if(ports.io.writeNew===undefined)return;const identity=ports.ownerIdentity===undefined?processIdentityOfV1(process.pid):ports.ownerIdentity();if(identity===undefined)return;const owner:FleetCollectPickupOwnerV1={version:1,kind:"collect-pickup-owner",id:request.id,requester:request.requester,origin:ports.origin,requestSha256:createHash("sha256").update(fleetCollectSignedTextV1(request)).digest("hex"),nonce:randomBytes(16).toString("hex"),...identity,observedAtMs:Date.now()},proof=ports.signing.sign(P.resultRole,P.ownerLabel,canonical(owner));if(fleetCollectProblemV1("PickupOwner",owner)!==undefined||proof===undefined||proof.origin!==ports.origin)return;ports.io.writeNew(ports.origin,`${P.ownerPrefix}${request.id}-${owner.nonce}${P.suffix}`,JSON.stringify({owner,signature:proof.signature}));}catch{}
}

const LATER=Symbol("later");

/** 🛎️ One request: `LATER` when nothing is decided yet (the record is not fully there, the store does not register the requester yet, the role is restarting), so the next pickup of the same process looks again, at most one request lifetime from the first look; otherwise whether it was answered. */
async function decide(ports:FleetCollectWorkerPortsV1,state:FleetCollectWorkerStateV1,requester:string,name:string):Promise<boolean|typeof LATER>{
 const text=ports.io.read(requester,name);
 let envelope:unknown;try{envelope=JSON.parse(text??"");}catch{return LATER;}
 if(fleetCollectProblemV1("Envelope",envelope)!==undefined)return LATER;
 const{request,signature}=envelope as FleetCollectEnvelopeV1;
 if(request.target!==ports.origin||request.requester!==requester||name!==fleetCollectNamesV1.request(request.id))return false;
 if(ports.io.read(ports.origin,fleetCollectNamesV1.result(request.id))!==undefined||ports.now()>=request.expiresAtMs)return false;
 const last:{state:"none"|FleetCollectResultV1["state"]}={state:"none"},refuse=(refusal:FleetCollectRefusalV1):boolean=>{
  const at=ports.now();publish(ports,last,{version:1,kind:"collect-result",id:request.id,requester,origin:ports.origin,state:"refused",dryRun:request.dryRun,startedAtMs:at,updatedAtMs:at,finishedAtMs:at,durationMs:0,bytes:0,progress:{done:0,total:request.classes.length,current:null},classes:[],refusal});return true;
 };
 const verdict=await ports.signing.verify(requester,P.requestRole,P.requestLabel,fleetCollectSignedTextV1(request),signature);
 if(verdict===undefined)return LATER;
 if(!verdict)return refuse(fleetCollectRefusalV1("bad-signature",{requester}));
 if(!fleetCollectPreviewScopeV1(request.classes,request.dryRun))return false;
 if(ports.signal?.aborted===true)return false;
 if(state.running===null&&ports.draining?.()===true)return LATER;
 const busy=state.running!==null?state.running:ports.busy();
 if(busy!==null)return refuse(fleetCollectRefusalV1("busy",{detail:busy}));
 state.running=request.id;
 observePickupOwnerV1(ports,request);
 ports.report(fleetCollectBothV1("worker.picked",{id:request.id,requester,classes:request.classes.join(", "),dry:request.dryRun?fleetCollectBothV1("line.dry"):""}));
 try{const result=await runFleetCollectRequestV1(ports,request,last);ports.report(fleetCollectBothV1("worker.finished",{id:request.id,state:result.state,bytes:formatDiskBytesV1(result.bytes??0)}));}
 finally{state.running=null;}
 return true;
}

async function handle(ports:FleetCollectWorkerPortsV1,state:FleetCollectWorkerStateV1,requester:string,name:string):Promise<boolean>{
 const key=`${requester}/${name}`;
 if(state.handled.has(key))return false;
 let outcome:boolean|typeof LATER=false;
 try{outcome=await decide(ports,state,requester,name);}
 finally{
  const first=state.waiting.get(key)??ports.now();
  if(outcome===LATER&&ports.now()-first<P.expiryMilliseconds)state.waiting.set(key,first);
  else{state.waiting.delete(key);state.handled.add(key);}
 }
 return outcome===true;
}

/** 🛎️ One pickup of a worker: looks into the origin directories of the fleet store, its own included, for requests addressed to this worker that have no result yet, verifies each against the key the store registers for its requester, answers at most `maximumRequestsPerTick` and runs them one after the other. A request whose record is not closed is ignored; one with a bad signature or while a collection already runs is refused with a typed reason; a request that expired is never run.
 * @see ./🧪️tests/🟦️.ts */
export async function pickUpFleetCollectV1(ports:FleetCollectWorkerPortsV1,state:FleetCollectWorkerStateV1):Promise<number>{
 let answered=0;
 for(const requester of ports.io.origins()){
  for(const name of ports.io.files(requester))if(name.startsWith(P.requestPrefix)&&name.endsWith(P.suffix)){
   if(answered>=P.maximumRequestsPerTick||ports.signal?.aborted===true)return answered;
   if(await handle(ports,state,requester,name))answered++;
  }
 }
 if(answered===0&&state.running===null&&ports.signal?.aborted!==true)answered+=await relieveFleetCollectPressureV1(ports,state);
 return answered;
}

/** 🧠️ The record of one self-started collection: when it started, the free bytes and the floor it saw and, once it completed, the free bytes it left. */
export type FleetCollectPressureRunV1=Readonly<{version:1;atMs:number;freeBytes:number;floorBytes:number;freeBytesAfter?:number}>;
/** ⚖️ Whether the worker starts a collection of its own now and why: `above-floor`, `cooldown` and `unchanged` start nothing. */
export type FleetCollectPressureVerdictV1="above-floor"|"cooldown"|"unchanged"|"first"|"critical"|"floor-changed"|"unfinished"|"productive"|"disk-fell"|"aged";

/** ⚖️ The rule of the worker's own warden. Below the floor and one `cooldownMilliseconds` after the last start it collects again when something relevant changed: the volume holds less than one `stepBytes` (really short, never suppressed), the floor moved, the last run did not complete, it gained at least a step (there may be more), the free space fell a step below what it left, or `agedMilliseconds` passed (holds and leases expire with time). A run that found less than a step is otherwise not repeated. Pure.
 * @see ./🧪️tests/🔁️pressure-repeat/🟦️.ts */
export function fleetCollectPressureVerdictV1(volume:Readonly<{freeBytes:number;floorBytes:number;stepBytes:number}>,last:FleetCollectPressureRunV1|undefined,nowMs:number,rules:Readonly<{cooldownMilliseconds:number;agedMilliseconds:number}>=P.pressure):FleetCollectPressureVerdictV1{
 if(volume.freeBytes>=volume.floorBytes)return"above-floor";
 if(last===undefined)return"first";
 if(nowMs-last.atMs<rules.cooldownMilliseconds)return"cooldown";
 if(volume.freeBytes<volume.stepBytes)return"critical";
 if(volume.floorBytes!==last.floorBytes)return"floor-changed";
 if(last.freeBytesAfter===undefined)return"unfinished";
 if(last.freeBytesAfter-last.freeBytes>=volume.stepBytes)return"productive";
 if(last.freeBytesAfter-volume.freeBytes>=volume.stepBytes)return"disk-fell";
 return nowMs-last.atMs>=rules.agedMilliseconds?"aged":"unchanged";
}

/** 🧯️ The classes a worker collects by itself under disk pressure, cheapest first; the list of the schema's `pressure.classes` stays with the installed native status until the next native build takes this one over.
 * @see ./🧯️pressure/🔣️.json */
export const FLEET_COLLECT_PRESSURE_CLASSES_V1=pressure.classes as readonly FleetCollectClassV1[];

/** 🛟️ The worker's own warden: when `fleetCollectPressureVerdictV1` says so, nothing runs and the role is not draining, the worker issues a request to itself for the classes of `FLEET_COLLECT_PRESSURE_CLASSES_V1` that this pickup collects (the pickup of the cache host collects none of them, so it asks for nothing) and runs it like any other request (result, progress and `last` record included), without a human or a coordinator. It remembers the run through `pressureRecord`, so a restarted role does not repeat it. A request it issues to itself has no file to withdraw; the signal ends it. Answers 1 when it ran.
 * @see ./🧪️tests/🔁️pressure-repeat/🟦️.ts */
export async function relieveFleetCollectPressureV1(ports:FleetCollectWorkerPortsV1,state:FleetCollectWorkerStateV1):Promise<number>{
 const classes=FLEET_COLLECT_PRESSURE_CLASSES_V1.filter(name=>ports.collectors[name]!==undefined);
 if(classes.length===0)return 0;
 const at=ports.now(),volume=ports.pressure?.();
 if(volume===undefined||volume===null||ports.draining?.()===true||ports.busy()!==null)return 0;
 const verdict=fleetCollectPressureVerdictV1(volume,ports.pressureRecord?.read()??state.lastPressure,at);
 if(verdict==="above-floor"||verdict==="cooldown"||verdict==="unchanged")return 0;
 const started:FleetCollectPressureRunV1={version:1,atMs:at,freeBytes:volume.freeBytes,floorBytes:volume.floorBytes},remember=(run:FleetCollectPressureRunV1):void=>{state.lastPressure=run;ports.pressureRecord?.write(run);};
 remember(started);
 const request=createFleetCollectRequestV1({requester:ports.origin,target:ports.origin,classes,dryRun:false,nowMs:at});
 state.running=request.id;
 ports.report(fleetCollectBothV1("worker.pressure",{id:request.id,free:formatDiskBytesV1(volume.freeBytes),floor:formatDiskBytesV1(volume.floorBytes)}));
 try{
  const result=await runFleetCollectRequestV1(ports,request,{state:"none"},true),left=ports.pressure?.();
  if(left!=null&&result.state==="done"&&result.classes.every(row=>row.state==="done")){
   remember({...started,freeBytesAfter:left.freeBytes});
   if(left.freeBytes<left.floorBytes&&left.freeBytes-volume.freeBytes<left.stepBytes)ports.report(fleetCollectBothV1("worker.pressure-settled",{free:formatDiskBytesV1(left.freeBytes),step:formatDiskBytesV1(left.stepBytes),hours:P.pressure.agedMilliseconds/3600000}));
  }
 }catch(error){ports.report(String((error as Error)?.message??error));}
 finally{state.running=null;}
 return 1;
}

/** 🛎️ A pickup: `tick` answers the requests that wait, `running` says whether a request is being run right now (the restart of the role drains it), `stop` withdraws a running request. */
export type FleetCollectPickupV1=Readonly<{tick():Promise<number>;running():boolean;stop():Promise<void>}>;

/** 📮️ Runs one pickup at a time and lets a departing worker publish its signed cancellation before stopping.
 * @see ./🧪️tests/🟦️.ts */
export function createFleetCollectPickupV1(ports:FleetCollectWorkerPortsV1):FleetCollectPickupV1{
 const state=createFleetCollectWorkerStateV1(),stop=new AbortController();
 const signal=ports.signal===undefined?stop.signal:AbortSignal.any([ports.signal,stop.signal]);
 const worker={...ports,signal};
 let active:Promise<number>|undefined;
 return Object.freeze({
  async tick():Promise<number>{
   const at=ports.now();
   if(signal.aborted||active!==undefined||state.lastPickupAt!==undefined&&at-state.lastPickupAt<P.pollMilliseconds)return 0;
   state.lastPickupAt=at;
   active=pickUpFleetCollectV1(worker,state).catch(()=>0).finally(()=>{active=undefined;});
   return active;
  },
  running:()=>state.running!==null,
  async stop():Promise<void>{stop.abort();await active;},
 });
}

export type FleetCollectTargetV1=Readonly<{origin:string;id:string;expiresAtMs:number}>;
export type FleetCollectRowV1=Readonly<{target:string;id:string;state:FleetCollectStateV1;result?:FleetCollectResultV1}>;

/** ⏳️ Waits for the answers of the given requests for at most `waitSeconds` (declared, bounded by `maximumWaitSeconds`), polling every `waitPollMilliseconds`; `onUpdate` hears every change of a state or of the progress of a worker. On `signal` it withdraws every request that is not final (a worker that has not started never will, one that runs stops after its current class) and returns `cancelled`; when the time is up it returns `timeout` and leaves the requests with their workers.
 * @see ./🧪️tests/🟦️.ts */
export async function waitFleetCollectV1(input:Readonly<{io:FleetCollectIoV1;signing:FleetCollectSigningV1;requester:string;targets:readonly FleetCollectTargetV1[];waitSeconds:number;now():number;sleep(milliseconds:number,signal?:AbortSignal):Promise<void>;signal?:AbortSignal;onUpdate?(row:FleetCollectRowV1):void}>):Promise<Readonly<{outcome:"finished"|"timeout"|"cancelled";rows:readonly FleetCollectRowV1[]}>>{
 const deadline=input.now()+Math.min(input.waitSeconds,P.maximumWaitSeconds)*1000,seen=new Map<string,string>(),rows=new Map<string,FleetCollectRowV1>();
 const final=(state:FleetCollectStateV1):boolean=>state==="done"||state==="refused"||state==="expired"||state==="cancelled";
 for(;;){
  for(const target of input.targets){
   if(rows.has(target.id)&&final(rows.get(target.id)!.state))continue;
   const result=await readFleetCollectResultV1(input.io,input.signing,{id:target.id,requester:input.requester,target:target.origin}),state=fleetCollectStateV1({expiresAtMs:target.expiresAtMs,nowMs:input.now(),...result===undefined?{}:{result}}),row:FleetCollectRowV1={target:target.origin,id:target.id,state,...result===undefined?{}:{result}},key=`${state}/${result?.progress.done}/${result?.progress.current}`;
   rows.set(target.id,row);
   if(seen.get(target.id)!==key){seen.set(target.id,key);input.onUpdate?.(row);}
  }
  const all=[...rows.values()];
  if(all.length===input.targets.length&&all.every(row=>final(row.state)))return{outcome:"finished",rows:input.targets.map(target=>rows.get(target.id)!)};
  if(input.signal?.aborted===true){for(const target of input.targets)if(!final(rows.get(target.id)?.state??"requested"))input.io.remove(input.requester,fleetCollectNamesV1.request(target.id));return{outcome:"cancelled",rows:input.targets.map(target=>rows.get(target.id)!)};}
  if(input.now()>=deadline)return{outcome:"timeout",rows:input.targets.map(target=>rows.get(target.id)!)};
  await input.sleep(P.waitPollMilliseconds,input.signal).catch(()=>{});
 }
}

/** 🗂️ What `repo fleet status` shows of the last collection of a worker, read from its `collect-last.json` (read only, unverified: it is a display, not a decision): the age of the answer, its state, the bytes it freed and whether it was a dry run; `null` when there is none or it is not a closed record.
 * @see ./🧪️tests/🟦️.ts */
export function fleetCollectLastV1(text:string|undefined,nowMs:number):Readonly<{id:string;ageSeconds:number;state:FleetCollectResultV1["state"];bytes:number;dryRun:boolean}>|null{
 if(text===undefined)return null;
 try{
  const envelope=JSON.parse(text) as unknown;
  if(fleetCollectProblemV1("ResultEnvelope",envelope)!==undefined)return null;
  const result=(envelope as FleetCollectResultEnvelopeV1).result;
  return Object.freeze({id:result.id,ageSeconds:Math.max(0,Math.floor((nowMs-(result.finishedAtMs??result.updatedAtMs))/1000)),state:result.state,bytes:result.bytes??0,dryRun:result.dryRun});
 }catch{return null;}
}
/** 🗂️ The last collection of a worker as `repo fleet status` shows it. */
export type FleetCollectLastV1=NonNullable<ReturnType<typeof fleetCollectLastV1>>;

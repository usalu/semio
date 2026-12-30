/** 🛂️ Joins one native Picker page to the exact negotiated child action before registration. */
import { parseSignedOriginalMediaLoan, SignedOriginalMediaOwner, type SignedOriginalMediaLoan } from "./🟦️.ts";
import { PickerActionRegistry, type PickerIssuedAction } from "./action-owner.ts";
type Identity = Readonly<{activationGeneration:bigint;actionSequence:bigint}>;
type Control = Readonly<{tag:"custody-page"}> | Readonly<{tag:"custody-ack";val:Identity}>;
type Crossing = Readonly<{tag:"original-media-control";val:Readonly<{loan:SignedOriginalMediaLoan["loan"];owner:bigint;seq:bigint;kind:number;extent:0;control:Control}>}>;
type Step = (event:Crossing|undefined,observe:(ingress:unknown)=>void)=>Promise<void>;
const obj=(value:unknown):Record<string,unknown>=>{if(!value||typeof value!=="object"||Array.isArray(value))throw new Error("picker-custody.invalid-ack");return value as Record<string,unknown>};
const option=(value:unknown):unknown=>{if(value==null)return undefined;if(typeof value!=="object"||Array.isArray(value)||!("tag" in value))return value;const item=obj(value);if(item.tag==="none"&&Object.keys(item).length===1)return undefined;if(item.tag==="some"&&Object.keys(item).length===2)return item.val;throw new Error("picker-custody.invalid-ack")};
const u64=(value:unknown):value is bigint=>typeof value==="bigint"&&value>=0n&&value<=0xffffffffffffffffn;
function sameLoan(a:Record<string,unknown>,b:SignedOriginalMediaLoan["loan"]):boolean{return a.operationId===b.operationId&&a.generation===b.generation&&a.instanceId===b.instanceId&&a.documentId===b.documentId&&a.baseRevision===b.baseRevision}
function read(value:unknown,loan:SignedOriginalMediaLoan,seq:bigint,phase:Control["tag"]):{result:string;origin?:Identity}|undefined{
 const ingress=obj(value);if(!Number.isInteger(ingress.kind)||Number(ingress.kind)<0||Number(ingress.kind)>5)throw new Error("picker-custody.invalid-ack");
 const raw=option(ingress.originalMediaAck);if(raw===undefined)return undefined;const ack=obj(raw);
 if(!sameLoan(obj(ack.loan),loan.loan)||ack.owner!==BigInt(loan.loan.instanceId)||ack.seq!==seq||ack.kind!==loan.kind||ack.extent!==0||ack.phase!==phase||option(ack.pageIndex)!==undefined||option(ack.commit)!==undefined)throw new Error("picker-custody.foreign-ack");
 if(!["retry","pending","accepted","stale","refused"].includes(String(ack.result)))throw new Error("picker-custody.invalid-ack");
 const custody=option(ack.custody);if(custody===undefined)return {result:String(ack.result)};const origin=obj(custody);
 if(Object.keys(origin).length!==2||!u64(origin.activationGeneration)||!u64(origin.actionSequence))throw new Error("picker-custody.invalid-ack");
 return {result:String(ack.result),origin:{activationGeneration:origin.activationGeneration,actionSequence:origin.actionSequence}};
}
export async function registerPickerCustody(value:unknown,documentId:string,child:object,transportSequence:bigint,registry:PickerActionRegistry,owner:SignedOriginalMediaOwner,step:Step):Promise<PickerIssuedAction>{
 const loan=parseSignedOriginalMediaLoan(value,documentId);if(!u64(transportSequence)||transportSequence===0n)throw new Error("picker-custody.invalid-sequence");
 const cross=async(control:Control)=>{let offer=true;for(let turn=0;turn<16;turn++){let response:ReturnType<typeof read>;const event:Crossing|undefined=offer?{tag:"original-media-control",val:{loan:loan.loan,owner:BigInt(loan.loan.instanceId),seq:transportSequence,kind:loan.kind,extent:0,control}}:undefined;
  await step(event,ingress=>{const seen=read(ingress,loan,transportSequence,control.tag);if(seen)response=seen});
  if(response){if(response.result==="accepted")return response;if(response.result==="stale"||response.result==="refused")throw new Error("picker-custody.refused");offer=response.result==="retry"}else offer=false;
 }throw new Error("picker-custody.timeout")};
 const page=await cross({tag:"custody-page"});if(!page.origin)throw new Error("picker-custody.missing-origin");
 const action=registry.lookup(child,page.origin.activationGeneration,page.origin.actionSequence);
 if(!action||action.documentId!==loan.loan.documentId||action.instanceId!==loan.loan.instanceId)throw new Error("picker-custody.foreign-action");
 const ack=await cross({tag:"custody-ack",val:page.origin});if(ack.origin)throw new Error("picker-custody.invalid-ack");
 const retained=registry.acknowledge(child,page.origin.activationGeneration,page.origin.actionSequence);if(!retained||retained!==action)throw new Error("picker-custody.retired-action");
 owner.register(loan,action.sequence);
 return action;
}

import { parseBrowserActorActionRequestV1, parseBrowserActorOperationStartV1, type BrowserActorActionRequestV1, type BrowserActorOperationStartV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import { type typedOperationResult } from "@semio-tech/framework-actor/wire-turn";
import { TYPED_OPERATION_LANE_WINDOW_SELECTION } from "@semio-tech/framework-actor/wire-turn/turn-result";
import { parseWindowSelectionReceiptV1, type WindowSelectionReceiptV1 } from "../../../../🔌️plugin/🪟️window/🫧️transient/📃️text-selection/🟦️.ts";
import type { DocumentBrowserActorChild } from "../../🧩️actor-wire-helpers/🟦️.ts";
import type { DocumentExecutionTargetLease } from "../../🪪️execution-lease/🟦️.ts";

type Page = NonNullable<ReturnType<typeof typedOperationResult>>;
type Address = Readonly<{appId:string;windowKindId:string;windowId:string;actionId:string}>;
type Entry = {request:BrowserActorActionRequestV1;child:DocumentBrowserActorChild;address:Address;started:BrowserActorOperationStartV1|null;pending:{page:Page;receipt:WindowSelectionReceiptV1}|null;settled:boolean;busy:boolean};
const key=(page:Page)=>JSON.stringify([page.token.receiver,page.token.operation.toString(),page.token.generation.toString(),page.token.sequence,page.token.attempt]);
/** 🪟️ Holds one verified child action until its own selection page and native ACK settle. */
export class WorkerWindowSelectionReceiverV1 {
 private entry:Entry|null=null;
 private readonly lease:DocumentExecutionTargetLease;
 private readonly current:(child:DocumentBrowserActorChild)=>boolean;
 constructor(lease:DocumentExecutionTargetLease,current:(child:DocumentBrowserActorChild)=>boolean){this.lease=lease;this.current=current;}
 issue(child:DocumentBrowserActorChild,raw:BrowserActorActionRequestV1,address:Address):boolean{
  const request=parseBrowserActorActionRequestV1(raw);
  if(this.entry||!request.windowSelectionReceipt||request.payload.kind!=="app-command"||!this.current(child)||!this.lease.browserActorWindowSelectionNegotiated(child,address.appId,address.windowKindId,address.actionId)||!address.windowId)return false;
  this.entry={request,child,address:{...address},started:null,pending:null,settled:false,busy:false};return true;
 }
 matches(child:DocumentBrowserActorChild,sequence:number):boolean{const e=this.entry;return !!e&&e.child===child&&e.request.actionSequence===sequence&&this.current(child)}
 bindStarted(child:DocumentBrowserActorChild,raw:unknown):boolean{
  const e=this.entry;if(!e||e.child!==child||!this.current(child))return false;let started:BrowserActorOperationStartV1;try{started=parseBrowserActorOperationStartV1(raw)}catch{return false}
  if(e.started)return e.started.operationId===started.operationId&&e.started.generation===started.generation;if(e.pending&&(e.pending.page.token.operation.toString()!==started.operationId||e.pending.page.token.generation.toString()!==started.generation))return false;e.started=started;return true;
 }
 offer(child:DocumentBrowserActorChild,page:Page):boolean{
  const e=this.entry;if(!e||e.child!==child||e.settled||!this.current(child)||!this.lease.browserActorWindowSelectionNegotiated(child,e.address.appId,e.address.windowKindId,e.address.actionId)||page.lane!==TYPED_OPERATION_LANE_WINDOW_SELECTION||!(page.payload instanceof Uint8Array)||page.payload.length<1||page.payload.length>4096)return false;
  if(page.token.receiver!==e.request.instanceId||(e.started!==null&&(page.token.operation.toString()!==e.started.operationId||page.token.generation.toString()!==e.started.generation))||page.token.attempt===0)return false;
  let value:WindowSelectionReceiptV1;try{value=parseWindowSelectionReceiptV1(JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(page.payload)))}catch{return false}
  if(value.instanceId!==page.token.receiver||value.operationId!==page.token.operation.toString()||value.operationGeneration!==page.token.generation.toString()||value.activationGeneration!==e.request.activationGeneration||value.actionSequence!==String(e.request.actionSequence)||value.windowId!==e.address.windowId||value.windowKindId!==e.address.windowKindId)return false;
  if(e.pending)return key(e.pending.page)===key(page)&&e.pending.page.payload.length===page.payload.length&&e.pending.page.payload.every((b,i)=>b===page.payload[i]);
  e.pending={page:{...page,token:{...page.token},payload:page.payload.slice(),acknowledgement:structuredClone(page.acknowledgement)},receipt:value};return true;
 }
 pending(child:DocumentBrowserActorChild):Readonly<{page:Page;receipt:WindowSelectionReceiptV1}>|null{const e=this.entry;if(!e||e.child!==child||e.settled||!e.started||!e.pending||!this.current(child))return null;return {page:{...e.pending.page,token:{...e.pending.page.token},payload:e.pending.page.payload.slice(),acknowledgement:structuredClone(e.pending.page.acknowledgement)},receipt:structuredClone(e.pending.receipt)};}
 async settle(child:DocumentBrowserActorChild,page:Page,confirm:(page:Page)=>Promise<boolean>):Promise<WindowSelectionReceiptV1|null>{
  const e=this.entry,p=e?.pending;if(!e||e.child!==child||!e.started||!p||e.settled||e.busy||!this.current(child)||key(p.page)!==key(page))return null;e.busy=true;
  try{if(!await confirm(structuredClone(p.page))||this.entry!==e||e.pending!==p||!this.current(child)||!this.lease.browserActorWindowSelectionNegotiated(child,e.address.appId,e.address.windowKindId,e.address.actionId))return null;e.settled=true;return structuredClone(p.receipt)}catch{return null}finally{e.busy=false}
 }
 close():void{this.entry=null}
}

/** 🔁️ Drives the separate native selection ACK control, checking every echoed owner field. */
export async function confirmWindowSelectionAckV1(page:Page,receipt:WindowSelectionReceiptV1,current:()=>boolean,turn:(event:unknown)=>Promise<unknown>):Promise<boolean>{
 const base={instance:page.token.receiver,activationGeneration:BigInt(receipt.activationGeneration),actionSequence:BigInt(receipt.actionSequence),operation:page.token.operation,operationGeneration:BigInt(receipt.operationGeneration),pageGeneration:page.token.generation,sequence:page.token.sequence,attempt:page.token.attempt,requestId:BigInt(receipt.actionSequence)};
 if(base.requestId===0n||base.operation!==BigInt(receipt.operationId)||base.pageGeneration!==base.operationGeneration||base.instance!==receipt.instanceId)return false;
 for(const phase of ["request","poll","release"] as const){
  let done=false;for(let i=0;i<1024;i++){
   if(!current())return false;let raw:unknown;try{raw=await turn({tag:"window-selection-control",val:{...base,phase}})}catch{return false}if(!current())return false;
   if(!raw||typeof raw!=="object")return false;const status=(raw as Record<string,unknown>).commandIngress;if(!status||typeof status!=="object")return false;
   const ack=(status as Record<string,unknown>).windowSelectionAck;if(ack===undefined||ack===null)continue;if(typeof ack!=="object")return false;const row=ack as Record<string,unknown>;
   if(row.phase!==phase||Object.entries(base).some(([field,value])=>row[field]!==value)||typeof row.result!=="number"||!Number.isInteger(row.result)||row.result<0||row.result>2)return false;
   if(row.result===2)return false;if(row.result===1){done=true;break}
  }if(!done)return false;
 }return true;
}

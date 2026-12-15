import {browserActorActionOwnerMatchesV1, parseBrowserActorActionRequestV1, parseBrowserActorActionResultV1, type BrowserActorActionOwnerV1, type BrowserActorActionRequestV1, type BrowserActorActionResultV1} from "../../🟦️.ts";
import {CommitWitnessAssemblerV1, type CommitWitnessHashV1, type CommitWitnessV1} from "../🟦️.ts";

type Entry={request:BrowserActorActionRequestV1; assembler:CommitWitnessAssemblerV1|null; operation:{operationId:string;generation:string}|null; resolve:(value:CommitWitnessV1)=>void; reject:(reason:Error)=>void; timer:ReturnType<typeof setTimeout>; settling:boolean};
/** 📬️ Retains bounded post-reply witnesses for one displayed actor lifetime. */
export class CommitWitnessReceiversV1 {
 private readonly entries=new Map<number,Entry>();
 private closed=false;
 private lastSequence=0;
 private readonly hash:CommitWitnessHashV1;private readonly capacity: number;private readonly timeoutMs: number;private readonly retired?:(request:BrowserActorActionRequestV1,complete:boolean)=>void;
 constructor(hash:CommitWitnessHashV1,capacity=8,timeoutMs=30000,retired?:(request:BrowserActorActionRequestV1,complete:boolean)=>void){this.hash=hash;this.capacity=capacity;this.timeoutMs=timeoutMs;this.retired=retired;if(!Number.isSafeInteger(capacity)||capacity<1||capacity>32||!Number.isSafeInteger(timeoutMs)||timeoutMs<1||timeoutMs>300000)throw Error("commit receiver: invalid bounds");}
 reserve(raw:BrowserActorActionRequestV1):{result:Promise<CommitWitnessV1>;cancel:()=>void}{
  const request=parseBrowserActorActionRequestV1(raw);
  if(this.closed||request.payload.kind!=="app-command"||request.actionSequence<=this.lastSequence||this.entries.size>=this.capacity)throw Error("commit receiver: admission refused");
  this.lastSequence=request.actionSequence;
  let resolve!:(value:CommitWitnessV1)=>void,reject!:(reason:Error)=>void;
  const result=new Promise<CommitWitnessV1>((yes,no)=>{resolve=yes;reject=no;});
  const entry:Entry={request,assembler:null,operation:null,resolve,reject,timer:setTimeout(()=>this.fail(entry,"commit receiver: timed out"),this.timeoutMs),settling:false};
  this.entries.set(request.actionSequence,entry);
  return {result,cancel:()=>this.fail(entry,"commit receiver: cancelled")};
 }
 started(raw:BrowserActorActionResultV1):boolean{
  let result:BrowserActorActionResultV1;try{result=parseBrowserActorActionResultV1(raw);}catch{return false;}
  const e=this.entries.get(result.actionSequence);if(!e||!browserActorActionOwnerMatchesV1(e.request,result)||e.assembler||e.settling)return false;
  if(result.outcome!=="guest-applied"||!result.started){this.fail(e,"commit receiver: action did not start");return true;}
  e.operation=result.started;e.assembler=new CommitWitnessAssemblerV1(result.started,this.hash);return true;
 }
 fragment(owner:BrowserActorActionOwnerV1,value:unknown):boolean{
  const e=this.match(owner,value);if(!e||!e.assembler||e.settling)return false;
  try{e.assembler.fragment(value);return true;}catch{return false;}
 }
 async terminal(owner:BrowserActorActionOwnerV1,value:unknown):Promise<boolean>{
  const e=this.match(owner,value);if(!e||!e.assembler||e.settling)return false;e.settling=true;
  try{const witness=await e.assembler.terminal(value);if(this.entries.get(e.request.actionSequence)!==e)return false;this.remove(e,true);e.resolve(witness);return true;}catch{this.fail(e,"commit receiver: terminal refused");return false;}
 }
 cancel(owner:BrowserActorActionOwnerV1):void{const e=this.entries.get(owner.actionSequence);if(e&&browserActorActionOwnerMatchesV1(e.request,owner))this.fail(e,"commit receiver: action retired");}
 close():void{if(this.closed)return;this.closed=true;for(const e of this.entries.values())this.fail(e,"commit receiver: owner retired");}
 private match(owner:BrowserActorActionOwnerV1,value:unknown):Entry|undefined{
  const e=this.entries.get(owner.actionSequence);if(!e||!browserActorActionOwnerMatchesV1(e.request,owner)||!e.operation||value===null||typeof value!=="object")return;
  const row=value as Record<string,unknown>;if(row.operationId!==e.operation.operationId||row.generation!==e.operation.generation)return;return e;
 }
 private remove(e:Entry,complete=false):void{clearTimeout(e.timer);this.entries.delete(e.request.actionSequence);this.retired?.(e.request,complete);}
 private fail(e:Entry,reason:string):void{if(this.entries.get(e.request.actionSequence)!==e)return;this.remove(e);e.reject(Error(reason));}
}

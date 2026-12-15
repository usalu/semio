import {browserActorActionOwnerMatchesV1,type BrowserActorActionOwnerV1} from "@semio-tech/framework/browser-bundle/action-handoff";
import {decodeWitnessAbandonResponse,decodeWitnessAbandonSettled,encodeWitnessAbandonAccepted,encodeWitnessAbandonRelease,encodeWitnessAbandonRequest,type WitnessAbandonAction,type WitnessAbandonKey,type WitnessAbandonStatus} from "@semio-tech/framework-actor/wire-turn";
import type {WorkerWitnessReceiversV1} from "../🟦️.ts";
type Retirement=NonNullable<ReturnType<WorkerWitnessReceiversV1["retirementIdentity"]>>;
type Outcome=Readonly<{action:WitnessAbandonAction;status:WitnessAbandonStatus;key:WitnessAbandonKey}>;
type Track={owner:BrowserActorActionOwnerV1;child:object;retirement:Retirement;phase:WitnessAbandonAction|"done"};
type Exchange={track:Track;owner:BrowserActorActionOwnerV1;child:object;retirement:Retirement;key:WitnessAbandonKey;action:WitnessAbandonAction;request:Uint8Array;outcome:Outcome|null;accepted:Uint8Array|null;acceptedOffered:boolean};
const allowed:Readonly<Record<WitnessAbandonAction,readonly WitnessAbandonStatus[]>>={request:["pending","retry"],poll:["pending","ready","rejected"],ack:["acknowledged","retry"]};
const sameToken=(a:Retirement["token"],b:Retirement["token"])=>a===null?b===null:b!==null&&a.receiver===b.receiver&&a.operation===b.operation&&a.generation===b.generation&&a.sequence===b.sequence&&a.attempt===b.attempt;
const sameKey=(a:WitnessAbandonKey,b:WitnessAbandonKey)=>a.receiver===b.receiver&&a.operationId===b.operationId&&a.admissionGeneration===b.admissionGeneration&&a.requestId===b.requestId;
/** 🛑️ Serializes exact guest control exchanges independently of per-operation page escrow. */
export class WorkerWitnessControlV1 {
 private next=1n;private current:Exchange|null=null;private closed=false;private readonly tracks=new Map<number,Track>();private last:{child:object;owner:BrowserActorActionOwnerV1;outcome:Outcome}|null=null;
 private readonly receivers:WorkerWitnessReceiversV1;private readonly live:(child:object)=>boolean;private readonly retire:(owner:BrowserActorActionOwnerV1,child:object,birth:Retirement["birth"],token:Retirement["token"])=>boolean;
 constructor(receivers:WorkerWitnessReceiversV1,live:(child:object)=>boolean,retire:(owner:BrowserActorActionOwnerV1,child:object,birth:Retirement["birth"],token:Retirement["token"])=>boolean=()=>false){this.receivers=receivers;this.live=live;this.retire=retire;}
 private valid(e:Exchange,owner:BrowserActorActionOwnerV1,child:object):boolean{const current=this.receivers.retirementIdentity(owner,child);return e.child===child&&this.live(child)&&browserActorActionOwnerMatchesV1(e.owner,owner)&&!!current&&current.birth.operationId===e.retirement.birth.operationId&&current.birth.generation===e.retirement.birth.generation&&sameToken(current.token,e.retirement.token);}
 begin(owner:BrowserActorActionOwnerV1,child:object,action:WitnessAbandonAction):Uint8Array|null{
  if(this.closed||this.current||!this.live(child)||this.next>0xffffffffffffffffn)return null;const retirement=this.receivers.retirementIdentity(owner,child);if(!retirement||(retirement.token!==null&&retirement.token.receiver!==owner.instanceId))return null;
  let track=this.tracks.get(owner.actionSequence);if(track){if(track.phase!==action||track.child!==child||!browserActorActionOwnerMatchesV1(track.owner,owner)||track.retirement.birth.operationId!==retirement.birth.operationId||track.retirement.birth.generation!==retirement.birth.generation||!sameToken(track.retirement.token,retirement.token))return null;}else{if(action!=="request"||this.tracks.size>=this.receivers.escrowLimit)return null;track={owner:structuredClone(owner),child,retirement,phase:"request"};}
  try{const key={receiver:owner.instanceId,operationId:retirement.birth.operationId,admissionGeneration:retirement.birth.generation,requestId:this.next.toString()};const request=encodeWitnessAbandonRequest(action,key);this.next++;this.tracks.set(owner.actionSequence,track);this.current={track,owner:structuredClone(owner),child,retirement,key,action,request,outcome:null,accepted:null,acceptedOffered:false};return request.slice();}catch{return null;}
 }
 retry(owner:BrowserActorActionOwnerV1,child:object,action?:WitnessAbandonAction):Uint8Array|null{const e=this.current;return e&&(!action||action===e.action)&&this.valid(e,owner,child)&&!e.outcome?e.request.slice():null;}
 receive(child:object,bytes:Uint8Array):boolean{const decoded=decodeWitnessAbandonResponse(bytes);if(!decoded||!this.live(child))return false;const last=this.last;if(last&&last.child===child&&decoded.action===last.outcome.action&&decoded.tag===last.outcome.status&&sameKey(decoded.key,last.outcome.key))return true;const e=this.current;if(!e||e.child!==child||!this.valid(e,e.owner,child))return false;if(decoded.action!==e.action||!sameKey(decoded.key,e.key)||!allowed[e.action].includes(decoded.tag))return false;if(e.outcome)return e.outcome.status===decoded.tag;const outcome={action:e.action,status:decoded.tag,key:{...e.key}};e.outcome=outcome;e.accepted=encodeWitnessAbandonAccepted(outcome.status,outcome.action,outcome.key);return true;}
 acceptance(owner:BrowserActorActionOwnerV1,child:object,action?:WitnessAbandonAction):Uint8Array|null{const e=this.current;if(!e||(action&&action!==e.action)||!this.valid(e,owner,child)||!e.accepted)return null;e.acceptedOffered=true;return e.accepted.slice();}
 /** ✅️ Advances only on the exact settled effect from the same live guest child. */
 settle(owner:BrowserActorActionOwnerV1,child:object,bytes:Uint8Array):Outcome|null{
  const decoded=decodeWitnessAbandonSettled(bytes);if(!decoded||!this.live(child))return null;const last=this.last;
  if(last&&last.child===child&&browserActorActionOwnerMatchesV1(last.owner,owner)&&decoded.action===last.outcome.action&&decoded.tag===last.outcome.status&&sameKey(decoded.key,last.outcome.key))return {...last.outcome,key:{...last.outcome.key}};
  const e=this.current;if(!e)return null;
  if(!e.acceptedOffered||!e.outcome||!this.valid(e,owner,child)||decoded.action!==e.outcome.action||decoded.tag!==e.outcome.status||!sameKey(decoded.key,e.outcome.key)||this.tracks.get(owner.actionSequence)!==e.track)return null;
  const outcome=e.outcome;const final=outcome.action==="ack"&&outcome.status==="acknowledged";if(final&&!this.retire(owner,child,e.retirement.birth,e.retirement.token))return null;
  e.track.phase=outcome.action==="request"?(outcome.status==="pending"?"poll":"request"):outcome.action==="poll"?(outcome.status==="ready"?"ack":outcome.status==="pending"?"poll":"done"):(final?"done":"ack");
  if(final||e.track.phase==="done")this.tracks.delete(owner.actionSequence);this.current=null;this.last={child,owner:structuredClone(owner),outcome:{...outcome,key:{...outcome.key}}};return {...outcome,key:{...outcome.key}};
 }
 /** 📥️ Routes a guest-settled frame to its exact held current or last owner. */
 settleFromGuest(child:object,bytes:Uint8Array):Outcome|null{const decoded=decodeWitnessAbandonSettled(bytes);if(!decoded)return null;const e=this.current;if(e&&e.child===child&&e.outcome&&decoded.action===e.outcome.action&&decoded.tag===e.outcome.status&&sameKey(decoded.key,e.outcome.key))return this.settle(e.owner,child,bytes);const last=this.last;return last&&last.child===child&&decoded.action===last.outcome.action&&decoded.tag===last.outcome.status&&sameKey(decoded.key,last.outcome.key)?this.settle(last.owner,child,bytes):null;}
 /** ♻️ Returns the bounded exact release for the last guest-settled scalar. */
 release(child:object):Uint8Array|null{const last=this.last;return !this.current&&last&&last.child===child&&this.live(child)?encodeWitnessAbandonRelease(last.outcome.status,last.outcome.action,last.outcome.key):null;}
 close():void{this.closed=true;}
}

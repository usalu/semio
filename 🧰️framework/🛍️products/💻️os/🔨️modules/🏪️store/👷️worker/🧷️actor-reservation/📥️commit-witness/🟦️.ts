import {browserActorActionOwnerMatchesV1, parseBrowserActorActionRequestV1, parseBrowserActorActionResultV1, parseBrowserActorOperationStartV1, type BrowserActorActionOwnerV1, type BrowserActorActionRequestV1, type BrowserActorActionResultV1, type BrowserActorOperationStartV1} from "@semio-tech/framework/browser-bundle/action-handoff";
import {TYPED_OPERATION_LANE_COMMIT_WITNESS, type typedOperationResult} from "@semio-tech/framework-actor/wire-turn";
type TypedOperationPage=NonNullable<ReturnType<typeof typedOperationResult>>;
type PendingAck={key:string;token:TypedOperationPage["token"];ack:TypedOperationPage["acknowledgement"];payload:Uint8Array;terminal:boolean};
type Entry={request:BrowserActorActionRequestV1; child:object; started:BrowserActorOperationStartV1|null; posted:boolean; issued:boolean; cancelled:boolean; busy:boolean; pending:PendingAck|null; tokens:Set<string>; timer:ReturnType<typeof setTimeout>};
const tokenKey=(token:TypedOperationPage["token"])=>JSON.stringify([token.receiver,token.operation.toString(),token.generation.toString(),token.sequence,token.attempt]);
const sameOptionalToken=(a:TypedOperationPage["token"]|null,b:TypedOperationPage["token"]|null)=>a===null?b===null:b!==null&&tokenKey(a)===tokenKey(b);
/** 📬️ Holds worker-side witness custody until an authenticated actor receiver accepts a page. */
export class WorkerWitnessReceiversV1 {
 private readonly entries=new Map<number,Entry>();
 private closed=false;private lastSequence=0;
 private readonly capacity: number;private readonly timeoutMs: number;private readonly wake:(owner:BrowserActorActionOwnerV1,child:object)=>void;
 constructor(capacity=8,timeoutMs=30000,wake:(owner:BrowserActorActionOwnerV1,child:object)=>void=()=>{}){this.capacity=capacity;this.timeoutMs=timeoutMs;this.wake=wake;if(!Number.isSafeInteger(capacity)||capacity<1||capacity>32||!Number.isSafeInteger(timeoutMs)||timeoutMs<1||timeoutMs>300000)throw Error("worker witness: invalid capacity");}
 reserve(raw:BrowserActorActionRequestV1,child:object):void{const request=parseBrowserActorActionRequestV1(raw);if(this.closed||request.payload.kind!=="app-command"||request.actionSequence<=this.lastSequence||this.entries.size>=this.capacity)throw Error("worker witness: admission refused");this.lastSequence=request.actionSequence;const entry:Entry={request,child,started:null,posted:false,issued:false,cancelled:false,busy:false,pending:null,tokens:new Set(),timer:setTimeout(()=>this.retire(request.actionSequence),this.timeoutMs)};this.entries.set(request.actionSequence,entry);}
 get escrowLimit():number{return this.capacity;}
 escrowCapacity(child:object,receiver:number):number{if(this.closed)return 0;let count=0;for(const e of this.entries.values())if(!e.cancelled&&e.child===child&&e.request.instanceId===receiver)count++;return count;}
 escrowStarted(owner:BrowserActorActionOwnerV1,child:object):BrowserActorOperationStartV1|null{const e=this.entries.get(owner.actionSequence);if(!e||e.cancelled||!e.posted||e.child!==child||!browserActorActionOwnerMatchesV1(e.request,owner)||!e.started)return null;const birth=e.started;let matches=0;for(const other of this.entries.values())if(!other.cancelled&&other.child===child&&other.request.instanceId===owner.instanceId&&other.started?.operationId===birth.operationId&&other.started.generation===birth.generation)matches++;return matches===1?{...birth}:null;}
 postedOwner(child:object,receiver:number,birth:BrowserActorOperationStartV1):BrowserActorActionOwnerV1|null{
  for(const e of this.entries.values()){
   if(e.child!==child||e.request.instanceId!==receiver||e.started?.operationId!==birth.operationId||e.started.generation!==birth.generation||!this.escrowStarted(e.request,child))continue;
   const {kind: _kind,payload: _payload,commitWitness: _witness,...owner}=e.request;
   return owner;
  }
  return null;
 }
 markPosted(raw:BrowserActorActionResultV1,child:object):boolean{let result:BrowserActorActionResultV1;try{result=parseBrowserActorActionResultV1(raw);}catch{return false;}const e=this.entries.get(result.actionSequence);if(!e||e.cancelled||e.child!==child||e.posted||!e.started||!result.started||result.outcome!=="guest-applied"||!browserActorActionOwnerMatchesV1(e.request,result)||e.started.operationId!==result.started.operationId||e.started.generation!==result.started.generation)return false;e.posted=true;return true;}
 has(owner:BrowserActorActionOwnerV1,child:object):boolean{const e=this.entries.get(owner.actionSequence);return !!e&&!e.cancelled&&e.child===child&&browserActorActionOwnerMatchesV1(e.request,owner);}
 markDispatched(owner:BrowserActorActionOwnerV1,child:object):boolean{const e=this.entries.get(owner.actionSequence);if(!e||e.cancelled||e.issued||e.child!==child||!browserActorActionOwnerMatchesV1(e.request,owner))return false;e.issued=true;return true;}
 bindStarted(owner:BrowserActorActionOwnerV1,child:object,raw:unknown):boolean{const e=this.entries.get(owner.actionSequence);if(!e||!e.issued||e.child!==child||!browserActorActionOwnerMatchesV1(e.request,owner))return false;let birth:BrowserActorOperationStartV1;try{birth=parseBrowserActorOperationStartV1(raw);}catch{return false;}if(e.started)return e.started.operationId===birth.operationId&&e.started.generation===birth.generation;e.started={...birth};if(e.cancelled)this.wake(e.request,e.child);return true;}
 start(raw:BrowserActorActionResultV1,child:object):boolean{let result:BrowserActorActionResultV1;try{result=parseBrowserActorActionResultV1(raw);}catch{return false;}const e=this.entries.get(result.actionSequence);if(!e||(e.cancelled&&!e.issued)||e.child!==child||!browserActorActionOwnerMatchesV1(e.request,result))return false;if(e.started)return result.outcome==="guest-applied"&&!!result.started&&e.started.operationId===result.started.operationId&&e.started.generation===result.started.generation;if(result.outcome!=="guest-applied"||!result.started){if(e.issued)this.retire(result.actionSequence);else this.remove(result.actionSequence);return true;}e.started={...result.started};return true;}
 async offer(owner:BrowserActorActionOwnerV1,child:object,birth:BrowserActorOperationStartV1,page:TypedOperationPage,accept:(payload:Uint8Array)=>Promise<boolean>,terminal=false):Promise<TypedOperationPage["acknowledgement"]|null>{
  const e=this.entries.get(owner.actionSequence),started=this.escrowStarted(owner,child);
  if(!e||!started||e.busy||birth.operationId!==started.operationId||birth.generation!==started.generation||page.lane!==TYPED_OPERATION_LANE_COMMIT_WITNESS||page.token.receiver!==owner.instanceId||page.token.operation.toString()!==birth.operationId||page.payload.byteLength<1||page.payload.byteLength>4096||e.tokens.size>=257)return null;
  const key=tokenKey(page.token);if(e.tokens.has(key))return null;
  if(e.pending){const p=e.pending;return p.key===key&&p.terminal===terminal&&p.payload.length===page.payload.length&&p.payload.every((v,i)=>v===page.payload[i])?structuredClone(p.ack):null;}
  const ack=structuredClone(page.acknowledgement),payload=page.payload.slice();e.busy=true;
  try{if(!await accept(payload)||this.entries.get(owner.actionSequence)!==e||!this.escrowStarted(owner,child))return null;e.pending={key,token:{...page.token},ack,payload,terminal};return structuredClone(ack);}catch{return null;}finally{e.busy=false;}
 }
 /** ✅️ Settles only an exact guest-confirmed ACK; failed dispatch retains the accepted page. */
 async acknowledge(owner:BrowserActorActionOwnerV1,child:object,birth:BrowserActorOperationStartV1,token:TypedOperationPage["token"],confirm:(ack:TypedOperationPage["acknowledgement"])=>Promise<boolean>):Promise<boolean>{
  const e=this.entries.get(owner.actionSequence),p=e?.pending,started=this.escrowStarted(owner,child);
  if(!e||!p||!started||e.busy||started.operationId!==birth.operationId||started.generation!==birth.generation||p.key!==tokenKey(token))return false;
  e.busy=true;
  try{if(!await confirm(structuredClone(p.ack))||this.entries.get(owner.actionSequence)!==e||!this.escrowStarted(owner,child)||e.pending!==p)return false;e.pending=null;e.tokens.add(p.key);if(p.terminal)this.remove(owner.actionSequence);return true;}catch{return false;}finally{e.busy=false;}
 }
 /** 🪪️ Returns only the represented pending page of the exact live posted receiver. */
 pendingIdentity(owner:BrowserActorActionOwnerV1,child:object):Readonly<{birth:BrowserActorOperationStartV1;token:TypedOperationPage["token"]}>|null{const e=this.entries.get(owner.actionSequence),birth=this.escrowStarted(owner,child);return e&&!e.busy&&birth&&e.pending?{birth,token:{...e.pending.token}}:null;}
 retirementIdentity(owner:BrowserActorActionOwnerV1,child:object):Readonly<{birth:BrowserActorOperationStartV1;token:TypedOperationPage["token"]|null}>|null{const e=this.entries.get(owner.actionSequence);if(!e||!e.cancelled||e.child!==child||!e.started||!browserActorActionOwnerMatchesV1(e.request,owner))return null;return {birth:{...e.started},token:e.pending?{...e.pending.token}:null};}
 retireSettled(owner:BrowserActorActionOwnerV1,child:object,birth:BrowserActorOperationStartV1,token:TypedOperationPage["token"]|null):boolean{const e=this.entries.get(owner.actionSequence),identity=this.retirementIdentity(owner,child);if(!e||!identity||identity.birth.operationId!==birth.operationId||identity.birth.generation!==birth.generation||!sameOptionalToken(identity.token,token))return false;this.remove(owner.actionSequence);return true;}
 /** 🗑️ Drops custody of a command the guest explicitly refused: it started no operation, so nothing is left to retire. */
 discard(owner:BrowserActorActionOwnerV1,child:object):void{const e=this.entries.get(owner.actionSequence);if(e&&e.child===child&&!e.started&&browserActorActionOwnerMatchesV1(e.request,owner))this.remove(owner.actionSequence);}
 cancel(owner:BrowserActorActionOwnerV1):void{const e=this.entries.get(owner.actionSequence);if(e&&browserActorActionOwnerMatchesV1(e.request,owner))this.retire(owner.actionSequence);}
 close():void{this.closed=true;for(const sequence of this.entries.keys())this.retire(sequence);}
 private retire(sequence:number):void{const e=this.entries.get(sequence);if(!e)return;if(!e.issued&&!e.pending){this.remove(sequence);return;}clearTimeout(e.timer);e.cancelled=true;this.wake(e.request,e.child);}
 private remove(sequence:number):void{const entry=this.entries.get(sequence);if(!entry)return;clearTimeout(entry.timer);this.entries.delete(sequence);}
}

type EscrowEntry={child:object;birth:BrowserActorOperationStartV1;page:TypedOperationPage;terminal:boolean};
/** 🧺️ Bounded pre-reply custody; only the exact live started receiver can inspect a held page. */
export class WorkerWitnessEscrowV1 {
 private readonly pages:EscrowEntry[]=[];
 private readonly receivers:WorkerWitnessReceiversV1;
 constructor(receivers:WorkerWitnessReceiversV1){this.receivers=receivers;}
 hold(child:object,page:TypedOperationPage):boolean{
  try{
   const token=page.token;if(page.lane!==TYPED_OPERATION_LANE_COMMIT_WITNESS||!(page.payload instanceof Uint8Array)||page.payload.byteLength<1||page.payload.byteLength>4096||!Number.isInteger(token.receiver)||token.receiver<0||token.receiver>0xffffffff||typeof token.operation!=="bigint"||token.operation<0n||token.operation>0xffffffffffffffffn)return false;
   const row:unknown=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(page.payload));if(row===null||typeof row!=="object"||Array.isArray(row))return false;const value=row as Record<string,unknown>;if(value.version!==1||(value.kind!=="fragment"&&value.kind!=="terminal"))return false;
   const birth=parseBrowserActorOperationStartV1({operationId:value.operationId,generation:value.generation});if(token.operation.toString()!==birth.operationId)return false;
   const active=this.receivers.escrowCapacity(child,token.receiver);if(!active||this.pages.length>=this.receivers.escrowLimit||this.pages.filter(e=>e.child===child&&e.page.token.receiver===token.receiver).length>=active||this.pages.some(e=>e.child===child&&e.page.token.receiver===token.receiver&&e.page.token.operation===token.operation))return false;
   this.pages.push({child,birth,terminal:value.kind==="terminal",page:{...page,token:{...token},payload:page.payload.slice(),acknowledgement:structuredClone(page.acknowledgement)}});return true;
  }catch{return false;}
 }
 next(child:object){
  for(const row of this.pages){
   if(row.child!==child)continue;
   const owner=this.receivers.postedOwner(child,row.page.token.receiver,row.birth);
   if(!owner)continue;
   const page=this.peek(owner,child);
   if(page)return {owner,birth:{...row.birth},page,terminal:row.terminal};
  }
  return null;
 }
 peek(owner:BrowserActorActionOwnerV1,child:object):TypedOperationPage|null{
  const started=this.receivers.escrowStarted(owner,child);if(!started)return null;const matches=this.pages.filter(e=>e.child===child&&e.page.token.receiver===owner.instanceId&&e.birth.operationId===started.operationId&&e.birth.generation===started.generation);if(matches.length!==1)return null;const page=matches[0]!.page;return {...page,token:{...page.token},payload:page.payload.slice(),acknowledgement:structuredClone(page.acknowledgement)};
 }
 /** ♻️ Returns a cancelled page only after the exact guest abandonment has settled. */
 retireSettled(owner:BrowserActorActionOwnerV1,child:object,birth:BrowserActorOperationStartV1,token:TypedOperationPage["token"]|null):boolean{
  const identity=this.receivers.retirementIdentity(owner,child);if(!identity||identity.birth.operationId!==birth.operationId||identity.birth.generation!==birth.generation||!sameOptionalToken(identity.token,token))return false;
  const index=this.pages.findIndex(e=>e.child===child&&e.page.token.receiver===owner.instanceId&&e.birth.operationId===birth.operationId&&e.birth.generation===birth.generation&&(token===null||tokenKey(e.page.token)===tokenKey(token)));if(token!==null&&index<0)return false;
  if(!this.receivers.retireSettled(owner,child,birth,token))return false;if(index>=0)this.pages.splice(index,1);return true;
 }
 /** ✅️ Releases the held copy only after the owner confirms the exact guest ACK. */
 async acknowledge(owner:BrowserActorActionOwnerV1,child:object,confirm:(ack:TypedOperationPage["acknowledgement"])=>Promise<boolean>):Promise<boolean>{
  const birth=this.receivers.escrowStarted(owner,child),page=this.peek(owner,child);if(!birth||!page)return false;const entry=this.pages.find(e=>e.child===child&&e.page.token.receiver===owner.instanceId&&e.birth.operationId===birth.operationId&&e.birth.generation===birth.generation&&tokenKey(e.page.token)===tokenKey(page.token));if(!entry)return false;
  if(!await this.receivers.acknowledge(owner,child,birth,page.token,confirm))return false;const index=this.pages.indexOf(entry);if(index<0)return false;this.pages.splice(index,1);return true;
 }
}

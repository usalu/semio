import {BrowserCustodyUnavailableV1,isBrowserLockUnavailableV1} from "../🔒️custody/🟦️.ts";
import {BROWSER_STORE_POLICY_V1,type BrowserLocksV1,type BrowserStoreChannelV1,type BrowserStoreV1} from "../🟦️.ts";

export type BrowserClaimV1=Readonly<{role:"editor";epoch:number}|{role:"viewer"}>;
export type BrowserTakeOverV1=BrowserClaimV1|Readonly<{role:"busy"}>;
export type BrowserProtectionV1="done"|"busy"|"unavailable";
export type BrowserTabHooksV1=Readonly<{
 /** 🛑️ Stops input, lets edits on their way arrive and stores them; `true` when everything is stored. */
 handOver(id:string):Promise<boolean>;
 /** 🤝️ The claim was released to the tab that asked. */
 handedOver(id:string):void;
 /** ↩️ The requester did not accept; resume the original owner. */
 handoverCancelled?(id:string):void;
 /** ⚡️ Another tab took the claim without an answer. */
 lost(id:string):void;
}>;
export type BrowserTabV1=Readonly<{
 claim(id:string):Promise<BrowserClaimV1>;
 takeOver(id:string):Promise<BrowserTakeOverV1>;
 protect(id:string,work:()=>Promise<void>):Promise<BrowserProtectionV1>;
 release(id:string):void;
 subscribePresence(listener:(id:string)=>void):()=>void;
 epoch(id:string):number|undefined;
}>;
type Message=Readonly<{handover:"ask"|"hearing"|"ready"|"accept"|"cancel"|"busy"|"handed";id:string;tab:string;request:string;window?:number}>;
type Presence=Readonly<{presence:"writer";id:string}>;
type Held={free():void;released?:Promise<void>;epoch?:number};
type ClaimAttempt={cancelled:boolean;admitting:boolean;result:Promise<BrowserClaimV1>};

/** ✍️ Which tab edits a document, decided by a Web Lock before any program starts and fenced by an epoch in the store. A tab that asks gets the document once the owner stored everything; an owner that does not answer at all is replaced, and its later writes are refused.
 * @see https://w3c.github.io/web-locks/ */
export function createBrowserTabV1(options:Readonly<{store:Pick<BrowserStoreV1,"claim">;locks:BrowserLocksV1|undefined;channel:BrowserStoreChannelV1;hooks:BrowserTabHooksV1;hearMs?:number;finishMs?:number;tab?:string}>):BrowserTabV1{
 const {store,locks,channel,hooks}=options,self=options.tab??crypto.randomUUID(),held=new Map<string,Held>(),protectedIds=new Set<string>();
 const waiting=new Map<string,{queue:Message[];wake?:()=>void}>(),offers=new Map<string,{tab:string;request:string;cancelled:boolean;resume():void;decide?:(accepted:boolean)=>void}>(),taking=new Map<string,Promise<BrowserTakeOverV1>>();
 const lockName=(id:string)=>`${BROWSER_STORE_POLICY_V1.name}:${id}`,guardName=(id:string)=>`${BROWSER_STORE_POLICY_V1.name}-guard:${id}`;
 const admissionName=(id:string)=>`${BROWSER_STORE_POLICY_V1.name}-admission:${id}`;
 const post=(handover:Message["handover"],id:string,tab:string,request:string,window?:number):void=>channel.postMessage({handover,id,tab,request,...window===undefined?{}:{window}} satisfies Message);
 const listeners=new Set<(id:string)=>void>();
 const announcePresence=(id:string):void=>{try{channel.postMessage({presence:"writer",id} satisfies Presence);}catch{}};
 const grab=(id:string,how:LockOptions):Promise<boolean>=>new Promise((granted,reject)=>{
  if(locks===undefined){reject(new BrowserCustodyUnavailableV1());return;}
  const released=Promise.withResolvers<void>(),mine:Held={free:()=>{},released:released.promise};
  let acquired=false,entered=false;
  Promise.resolve().then(()=>locks.request(lockName(id),how,lock=>{
   entered=true;
   if(lock===null){granted(false);return undefined;}
   acquired=true;
   return new Promise<void>(free=>{mine.free=free;held.set(id,mine);announcePresence(id);granted(true);});
  })).then(()=>{released.resolve();if(acquired)announcePresence(id);},error=>{
   released.resolve();
   if(!entered&&isBrowserLockUnavailableV1(error))reject(new BrowserCustodyUnavailableV1({cause:error}));else granted(false);
   if(acquired)announcePresence(id);
   if(held.get(id)===mine){held.delete(id);hooks.lost(id);}
  });
 });
 const pending=new Map<string,ClaimAttempt>();
 const releaseHeld=(id:string,mine=held.get(id)):void=>{
  if(held.get(id)===mine){held.delete(id);mine?.free();}
 };
 const claim=(id:string,how:LockOptions={ifAvailable:true}):Promise<BrowserClaimV1>=>{
  const running=pending.get(id);
  if(running&&!running.cancelled)return running.result;
  const viewer:BrowserClaimV1={role:"viewer"};
  const attempt:ClaimAttempt={cancelled:false,admitting:false,result:Promise.resolve().then(async():Promise<BrowserClaimV1>=>{
   if(running)await running.result.catch(()=>{});
   if(attempt.cancelled)return viewer;
   const epoch=held.get(id)?.epoch;
   if(epoch!==undefined)return {role:"editor",epoch};
   if(!locks)throw new BrowserCustodyUnavailableV1();
   let entered=false;
   try {
    return await locks.request(admissionName(id),{ifAvailable:true},async (guard):Promise<BrowserClaimV1>=>{
     entered=true;
     if(!guard||attempt.cancelled||!await grab(id,how))return viewer;
     const mine=held.get(id);
     if(!mine)return viewer;
     if(attempt.cancelled){releaseHeld(id,mine);return viewer;}
     attempt.admitting=true;
     try {
      const admitted=await store.claim(id);
      if(attempt.cancelled||held.get(id)!==mine)return viewer;
      mine.epoch=admitted;
      return {role:"editor",epoch:admitted};
     } catch(error) {
      releaseHeld(id,mine);
      if(attempt.cancelled)return viewer;
      throw error;
     } finally {
      attempt.admitting=false;
      if(attempt.cancelled)releaseHeld(id,mine);
     }
    });
   } catch(error) {
    if(!entered&&isBrowserLockUnavailableV1(error))throw new BrowserCustodyUnavailableV1({cause:error});
    throw error;
   }
  }).finally(()=>{if(pending.get(id)===attempt)pending.delete(id);})};
  pending.set(id,attempt);
  return attempt.result;
 };
 const release=(id:string):void=>{
  const attempt=pending.get(id);
  if(attempt){
   attempt.cancelled=true;
   if(attempt.admitting)return;
  }
  releaseHeld(id);
 };
 const answer=(request:string,kinds:readonly Message["handover"][],within:number):Promise<Message|null>=>new Promise(resolve=>{
  const inbox=waiting.get(request)!;
  let timer:ReturnType<typeof setTimeout>;
  const finish=(message:Message|null)=>{clearTimeout(timer);if(inbox.wake===check)inbox.wake=undefined;resolve(message);};
  const check=()=>{const index=inbox.queue.findIndex(message=>kinds.includes(message.handover));if(index>=0)finish(inbox.queue.splice(index,1)[0]!);};
  timer=setTimeout(()=>finish(null),within);inbox.wake=check;check();
 });
 channel.addEventListener("message",event=>{
  const presence=event.data as Partial<Presence>|null;
  if(presence?.presence==="writer"&&typeof presence.id==="string"){
   for(const listener of listeners)listener(presence.id);
   return;
  }
  const message=event.data as Partial<Message>|null;
  if(typeof message?.handover!=="string"||typeof message.id!=="string"||typeof message.tab!=="string"||typeof message.request!=="string")return;
  const {handover,id,tab,request}=message as Message;
  if(handover==="accept"||handover==="cancel"){
   const offer=offers.get(id);
   if(offer?.tab!==tab||offer.request!==request)return;
   if(handover==="cancel"){offer.cancelled=true;offer.resume();}
   offer.decide?.(handover==="accept"&&!offer.cancelled);
   return;
  }
  if(handover!=="ask"){
   if(tab===self){const inbox=waiting.get(request);if(inbox){inbox.queue.push(message as Message);inbox.wake?.();}}
   return;
  }
  if(protectedIds.has(id)||offers.has(id)){post("busy",id,tab,request);return;}
  const mine=held.get(id);
  if(!mine)return;
  if(!locks||mine.epoch===undefined){post("busy",id,tab,request);return;}
  let resumed=false;
  const offer={tab,request,cancelled:false,resume:()=>{if(!resumed&&held.get(id)===mine){resumed=true;hooks.handoverCancelled?.(id);}}} as {tab:string;request:string;cancelled:boolean;resume():void;decide?:(accepted:boolean)=>void};
  offers.set(id,offer);
  const window=typeof message.window==="number"&&Number.isFinite(message.window)?Math.max(1,Math.min(message.window,60_000)):30_000;
  void locks.request(guardName(id),{ifAvailable:true},async guard=>{
   if(!guard||offer.cancelled||held.get(id)!==mine){post("busy",id,tab,request);return;}
   post("hearing",id,tab,request);
   const deadline=setTimeout(()=>{offer.cancelled=true;offer.resume();offer.decide?.(false);},window);
   try{
    const stored=await hooks.handOver(id).catch(()=>false);
    if(!stored||offer.cancelled||held.get(id)!==mine){
     post("busy",id,tab,request);
     offer.resume();
     return;
    }
    const accepted=new Promise<boolean>(resolve=>{offer.decide=value=>{offer.decide=undefined;resolve(value);};});
    post("ready",id,tab,request);
    if(await accepted&&!offer.cancelled&&held.get(id)===mine){
     release(id);await mine.released;try{post("handed",id,tab,request);}finally{hooks.handedOver(id);}
    }else{
     post("busy",id,tab,request);
     offer.resume();
    }
   }finally{clearTimeout(deadline);}
  }).catch(()=>{offer.resume();}).finally(()=>{if(offers.get(id)===offer)offers.delete(id);});
 });
 const takeOverOnce=async(id:string):Promise<BrowserTakeOverV1>=>{
  if(protectedIds.has(id))return {role:"busy"};
  const free=await claim(id);
  if(free.role==="editor")return free;
  const request=crypto.randomUUID(),window=options.finishMs??30_000;
  waiting.set(request,{queue:[]});
  try{
   post("ask",id,self,request,window);
   const first=await answer(request,["hearing","busy"],options.hearMs??3_000);
   if(first===null){
    post("cancel",id,self,request);
    if(!locks)return {role:"busy"};
    return locks.request(guardName(id),{ifAvailable:true},async guard=>{
     if(!guard)return {role:"busy" as const};
     const state=await claim(id,{steal:true});
     return state.role==="editor"?state:{role:"busy" as const};
    });
   }
   if(first.handover==="busy")return {role:"busy"};
   const ready=await answer(request,["ready","busy"],window);
   if(ready===null){post("cancel",id,self,request);return {role:"busy"};}
   if(ready.handover==="busy")return {role:"busy"};
   post("accept",id,self,request);
   if(!locks)return {role:"busy"};
   return locks.request(guardName(id),{},async guard=>{
    if(!guard)return {role:"busy" as const};
    const state=await claim(id);
    return state.role==="editor"?state:{role:"busy" as const};
   });
  }finally{waiting.delete(request);}
 };

 return Object.freeze({
  claim,
  async protect(id,work){
   if(!locks)return "unavailable";
   if(held.has(id)||protectedIds.has(id))return "busy";
   let started=false;
   try{return await locks.request(guardName(id),{ifAvailable:true},async guard=>{
    if(!guard)return "busy" as const;
    return locks.request(lockName(id),{ifAvailable:true},async lock=>{
     if(!lock)return "busy" as const;
     protectedIds.add(id);started=true;
     try{await work();return "done" as const;}finally{protectedIds.delete(id);}
    });
   });}catch(error){if(started)throw error;return "unavailable";}
  },
  takeOver(id){
   let current=taking.get(id);
   if(!current){current=takeOverOnce(id).finally(()=>taking.delete(id));taking.set(id,current);}
   return current;
  },
  release,
  subscribePresence(listener){listeners.add(listener);return ()=>{listeners.delete(listener);};},
  epoch:id=>held.get(id)?.epoch,
 } satisfies BrowserTabV1);
}

/** 🔒️ The documents whose writer's lock another tab of this browser holds; none where the browser cannot say.
 * @see https://w3c.github.io/web-locks/#dom-lockmanager-query */
export async function documentsHeldElsewhereV1(locks:Pick<LockManager,"request"|"query">|undefined=globalThis.navigator?.locks):Promise<ReadonlySet<string>>{
 if(locks===undefined||typeof locks.query!=="function")return new Set();
 const prefix=`${BROWSER_STORE_POLICY_V1.name}:`,own=`${BROWSER_STORE_POLICY_V1.name}-asking:${crypto.randomUUID()}`;
 return locks.request(own,async()=>{
  const {held=[]}=await locks.query(),self=held.find(lock=>lock.name===own)?.clientId;
  return new Set(held.filter(lock=>lock.clientId!==self&&lock.name?.startsWith(prefix)).map(lock=>lock.name!.slice(prefix.length)));
 });
}

import {BROWSER_STORE_POLICY_V1,type BrowserLocksV1,type BrowserStoreChannelV1,type BrowserStoreV1} from "../🟦️.ts";

export type BrowserClaimV1=Readonly<{role:"editor";epoch:number}|{role:"viewer"}>;
export type BrowserTakeOverV1=BrowserClaimV1|Readonly<{role:"busy"}>;
export type BrowserTabHooksV1=Readonly<{
 /** 🛑️ Stops input, lets edits on their way arrive and stores them; `true` when everything is stored. */
 handOver(id:string):Promise<boolean>;
 /** 🤝️ The claim was released to the tab that asked. */
 handedOver(id:string):void;
 /** ⚡️ Another tab took the claim without an answer. */
 lost(id:string):void;
}>;
export type BrowserTabV1=Readonly<{
 claim(id:string):Promise<BrowserClaimV1>;
 takeOver(id:string):Promise<BrowserTakeOverV1>;
 release(id:string):void;
 epoch(id:string):number|undefined;
}>;
type Message=Readonly<{handover:"ask"|"hearing"|"busy"|"handed";id:string;tab:string}>;
type Held={free():void;epoch?:number};

/** ✍️ Which tab edits a document, decided by a Web Lock before any program starts and fenced by an epoch in the store. A tab that asks gets the document once the owner stored everything; an owner that does not answer at all is replaced, and its later writes are refused.
 * @see https://w3c.github.io/web-locks/ */
export function createBrowserTabV1(options:Readonly<{store:Pick<BrowserStoreV1,"claim">;locks:BrowserLocksV1|undefined;channel:BrowserStoreChannelV1;hooks:BrowserTabHooksV1;hearMs?:number;finishMs?:number;tab?:string}>):BrowserTabV1{
 const {store,locks,channel,hooks}=options,self=options.tab??crypto.randomUUID(),held=new Map<string,Held>(),waiting=new Map<string,(message:Message)=>void>();
 const post=(handover:Message["handover"],id:string,tab:string):void=>channel.postMessage({handover,id,tab} satisfies Message);
 const grab=(id:string,how:LockOptions):Promise<boolean>=>new Promise(granted=>{
  if(locks===undefined){held.set(id,{free:()=>{}});granted(true);return;}
  const mine:Held={free:()=>{}};
  locks.request(`${BROWSER_STORE_POLICY_V1.name}:${id}`,how,lock=>{
   if(lock===null){granted(false);return undefined;}
   return new Promise<void>(free=>{mine.free=free;held.set(id,mine);granted(true);});
  }).catch(()=>{granted(false);if(held.get(id)===mine){held.delete(id);hooks.lost(id);}});
 });
 const editor=async(id:string):Promise<BrowserClaimV1>=>{
  const mine=held.get(id)!;
  try {
   mine.epoch??=await store.claim(id);
   return {role:"editor",epoch:mine.epoch};
  } catch(error) {
   if(held.get(id)===mine) release(id);
   throw error;
  }
 };
 const pending=new Map<string,Promise<BrowserClaimV1>>();
 const claim=(id:string,how:LockOptions={ifAvailable:true}):Promise<BrowserClaimV1>=>{
  let running=pending.get(id);
  if(!running){running=(async():Promise<BrowserClaimV1>=>held.has(id)||await grab(id,how)?editor(id):{role:"viewer"})().finally(()=>pending.delete(id));pending.set(id,running);}
  return running;
 };
 const release=(id:string):void=>{const mine=held.get(id);held.delete(id);mine?.free();};
 const answer=(id:string,kinds:readonly Message["handover"][],within:number):Promise<Message|null>=>new Promise(resolve=>{const done=(message:Message|null):void=>{clearTimeout(timer);waiting.delete(id);resolve(message);},timer=setTimeout(done,within,null);waiting.set(id,message=>{if(kinds.includes(message.handover))done(message);});});
 channel.addEventListener("message",event=>{
  const message=event.data as Partial<Message>|null;
  if(typeof message?.handover!=="string"||typeof message.id!=="string"||typeof message.tab!=="string")return;
  const {handover,id,tab}=message as Message;
  if(handover!=="ask"){if(tab===self)waiting.get(id)?.(message as Message);return;}
  if(!held.has(id))return;
  post("hearing",id,tab);
  void hooks.handOver(id).catch(()=>false).then(stored=>{
   if(!stored){post("busy",id,tab);return;}
   release(id);post("handed",id,tab);hooks.handedOver(id);
  });
 });
 return Object.freeze({
  claim,
  async takeOver(id){
   const free=await claim(id);
   if(free.role==="editor")return free;
   const heard=answer(id,["hearing","handed","busy"],options.hearMs??3_000);
   post("ask",id,self);
   const first=await heard;
   if(first===null)return claim(id,{steal:true});
   const last=first.handover==="hearing"?await answer(id,["handed","busy"],options.finishMs??30_000):first;
   return last?.handover==="handed"?claim(id,{}):{role:"busy"};
  },
  release,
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

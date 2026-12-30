import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import type {BrowserStoreV1,RecordKeyV1} from "../../🟦️.ts";
import {withBrowserCustodyV1,type BrowserCustodyReleasePortV1} from "../🟦️.ts";
import {recoverBrowserCustodyV1} from "../🧹️recovery/🟦️.ts";

type Store=Pick<BrowserStoreV1,"custodyRecoveryPage"|"readCustody"|"retirePendingCustody"|"readRetiringCustody"|"finishCustody">;
type Wait=(milliseconds:number,signal:AbortSignal)=>Promise<void>;
const wait:Wait=(milliseconds,signal)=>new Promise(resolve=>{
 if(signal.aborted)return resolve();
 const finish=()=>{clearTimeout(timer);signal.removeEventListener("abort",finish);resolve();};
 const timer=setTimeout(finish,milliseconds);(timer as unknown as {unref?:()=>void}).unref?.();signal.addEventListener("abort",finish,{once:true});
});

export async function runBrowserCustodyRecoveryPassV1(store:Store,blobs:BrowserCustodyReleasePortV1,locks:Pick<LockManager,"request">,signal:AbortSignal,yieldTurn:()=>Promise<void>=()=>wait(0,signal)):Promise<Readonly<{scanned:number;recovered:number;blocked:number}>>{
 let cursor:RecordKeyV1|undefined,scanned=0,recovered=0,blocked=0;
 do{
  if(signal.aborted)break;
  const page=await store.custodyRecoveryPage(cursor,schema.definitions.CustodyProtocol.const.scanPageMaximum);
  for(const observed of page.items){
   if(signal.aborted)break;
   scanned++;
   if(observed.state==="active")continue;
   try{
    await withBrowserCustodyV1(locks,observed.id,async permit=>{
     if(signal.aborted)return;
     const current=await store.readCustody(observed.id,permit),retiring=await store.readRetiringCustody(observed.id,permit);
     const exact=current?.state==="pending"&&current.generation===observed.generation||retiring?.generation===observed.generation;
     if(!exact||signal.aborted)return;
     await recoverBrowserCustodyV1(store,blobs,observed.id,permit,signal);recovered++;
    });
   }catch{if(!signal.aborted)blocked++;}
   if(!signal.aborted)await yieldTurn();
  }
  cursor=page.next??undefined;
  if(cursor!==undefined&&!signal.aborted)await yieldTurn();
 }while(cursor!==undefined&&!signal.aborted);
 return {scanned,recovered,blocked};
}

export function startBrowserCustodyRecoveryV1(store:Store,blobs:BrowserCustodyReleasePortV1,locks:Pick<LockManager,"request">,options:Readonly<{wait?:Wait;onError?:(error:unknown)=>void}>={}):Readonly<{stop():void;done:Promise<void>}>{
 const controller=new AbortController(),pause=options.wait??wait,policy=schema.definitions.CustodyProtocol.const;
 const done=(async()=>{while(!controller.signal.aborted){
  let delay=policy.scanIdleMilliseconds;
  try{const result=await runBrowserCustodyRecoveryPassV1(store,blobs,locks,controller.signal,()=>pause(0,controller.signal));if(result.blocked)delay=policy.scanRetryMilliseconds;}
  catch(error){if(!controller.signal.aborted)options.onError?.(error);delay=policy.scanRetryMilliseconds;}
  if(!controller.signal.aborted)await pause(delay,controller.signal);
 }})();
 return {stop:()=>controller.abort(),done};
}

export function bindBrowserCustodyRecoveryV1(start:()=>Readonly<{stop():void;done:Promise<void>}>,events:Pick<EventTarget,"addEventListener"|"removeEventListener">|undefined):()=>void{
 let current:ReturnType<typeof start>|undefined=start(),closed=false;
 const hide=()=>{current?.stop();current=undefined;};
 const show=()=>{if(!closed&&!current)current=start();};
 events?.addEventListener("pagehide",hide);events?.addEventListener("pageshow",show);
 return ()=>{if(closed)return;closed=true;hide();events?.removeEventListener("pagehide",hide);events?.removeEventListener("pageshow",show);};
}

import type{ScriptProcessClockV1}from"../../🟦️.ts";
/** 🕰️ A clock whose time only moves when a test advances it: timers fire in due order at their own due time, and the promises they settle are flushed after each, so a stall, idle or notice limit of minutes runs in microseconds. */
export type VirtualScriptProcessClockV1=ScriptProcessClockV1&Readonly<{advance:(milliseconds:number)=>Promise<void>;skip:(milliseconds:number)=>void;pending:()=>number}>;
export function createVirtualScriptProcessClockV1(start:number=1_000_000):VirtualScriptProcessClockV1{
 let at=start,ids=0;const timers=new Map<number,{due:number;run:()=>void;every:number|undefined}>();
 const flush=async():Promise<void>=>{for(let round=0;round<6;round++)await Promise.resolve();};
 const add=(run:()=>void,milliseconds:number,every:number|undefined)=>{const id=++ids;timers.set(id,{due:at+Math.max(0,milliseconds),run,every});return Object.freeze({clear:()=>{timers.delete(id);}});};
 return Object.freeze({
  now:()=>at,
  monotonic:()=>at,
  every:(run:()=>void,milliseconds:number)=>add(run,milliseconds,Math.max(1,milliseconds)),
  after:(run:()=>void,milliseconds:number)=>add(run,milliseconds,undefined),
  sleep:(milliseconds:number,options?:Readonly<{signal?:AbortSignal}>)=>new Promise<void>((accept,refuse)=>{
   if(options?.signal?.aborted){refuse(options.signal.reason);return;}
   const timer=add(accept,milliseconds,undefined);options?.signal?.addEventListener("abort",()=>{timer.clear();refuse(options.signal!.reason);},{once:true});
  }),
  pending:()=>timers.size,
  skip:(milliseconds:number):void=>{at+=milliseconds;},
  advance:async(milliseconds:number):Promise<void>=>{
   const end=at+milliseconds;
   for(;;){
    let next:[number,{due:number;run:()=>void;every:number|undefined}]|undefined;
    for(const entry of timers)if(entry[1].due<=end&&(next===undefined||entry[1].due<next[1].due))next=entry;
    if(next===undefined)break;
    at=Math.max(at,next[1].due);if(next[1].every===undefined)timers.delete(next[0]);else next[1].due+=next[1].every;
    next[1].run();await flush();
   }
   at=end;await flush();
  },
 });
}

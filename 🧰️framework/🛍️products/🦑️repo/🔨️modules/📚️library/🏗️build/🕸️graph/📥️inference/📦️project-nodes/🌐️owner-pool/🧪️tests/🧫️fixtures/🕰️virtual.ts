import{createHash}from"node:crypto";
import{readFileSync,rmSync}from"node:fs";
import{join}from"node:path";
import type{ProjectClaimV1}from"../../../../../../🪪️graph-state/📦️project-records/🟦️.ts";
import{OWNER_POOL_POLICY_V1 as P,pullOwnerPoolV1,type OwnerPoolManifestV1,type OwnerPoolPointerV1,type OwnerPoolWaveSourceV1}from"../../🟦️.ts";

/** 🕰️ A clock that moves only when everything that can run has run: `sleep` registers a timer, `drive` lets the work go until it waits for nothing but a timer and then jumps to the earliest one, so a test measures the time its code asks for and never the time the host takes; a work that waits for no timer and does not end is an error. */
export type VirtualClockV1=Readonly<{now():number;sleep(milliseconds:number,signal?:AbortSignal):Promise<void>;drive<T>(work:Promise<T>):Promise<T>;requested:readonly number[]}>;

export function virtualClockV1(start:number=Date.now()):VirtualClockV1{
 type Timer={at:number;order:number;done:()=>void};
 const timers=new Set<Timer>(),requested:number[]=[];let at=start,order=0;
 const sleep=(milliseconds:number,signal?:AbortSignal)=>new Promise<void>(done=>{
  if(signal?.aborted===true){done();return;}
  requested.push(milliseconds);
  const timer:Timer={at:at+Math.max(0,milliseconds),order:order++,done};
  timers.add(timer);
  signal?.addEventListener("abort",()=>{timers.delete(timer);done();},{once:true});
 });
 const drive=async<T>(work:Promise<T>):Promise<T>=>{
  let settled=false;
  const outcome=work.then(value=>({value}),error=>({error})).finally(()=>{settled=true;});
  while(!settled){
   await new Promise<void>(next=>setImmediate(next));
   if(settled)break;
   const next=[...timers].sort((a,b)=>a.at-b.at||a.order-b.order)[0];
   if(next===undefined)throw new Error("the virtual clock is idle: the work waits for nothing and does not end");
   at=Math.max(at,next.at);
   for(const timer of[...timers].filter(row=>row.at<=at).sort((a,b)=>a.at-b.at||a.order-b.order)){timers.delete(timer);timer.done();}
  }
  const result=await outcome;
  if("error" in result)throw result.error;
  return result.value;
 };
 return{now:()=>at,sleep,drive,requested};
}

export type OwnerPoolClaimTableV1=Map<string,"held"|"stored">;
export type OwnerPoolClaimCountV1={asked:number;inflight:number;widest:number};
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");

/** 🗃️ The claim of the owners of a fleet from memory: the first asker is granted an owner, the next one finds it held, and a published owner is stored for all; one round trip takes `pause` and the widest number of round trips in flight is counted. */
export const memoryClaimV1=(table:OwnerPoolClaimTableV1,counter:OwnerPoolClaimCountV1,pause:(milliseconds:number)=>Promise<void>)=>async(unit:Readonly<{name:string}>):Promise<ProjectClaimV1>=>{
 counter.asked++;counter.inflight++;counter.widest=Math.max(counter.widest,counter.inflight);await pause(1);counter.inflight--;
 const held=table.get(unit.name);
 if(held==="stored")return{state:"stored"};if(held==="held")return{state:"held",by:"x"};
 table.set(unit.name,"held");
 return{state:"granted",digest:sha(unit.name),why:()=>"",code:()=>"",deterministic:()=>false,publish:async()=>{table.set(unit.name,"stored");return true;},abandon:async()=>{table.delete(unit.name);}};
};

/** 📼️ The waves of a pool from memory: the pointer lists the given manifests, the first `faults` reads of it do not answer. */
export function memoryWaveSourceV1(manifests:readonly OwnerPoolManifestV1[],faults:number=0):OwnerPoolWaveSourceV1&Readonly<{faulted():number}>{
 let left=faults,faulted=0;
 const pointer=async():Promise<OwnerPoolPointerV1|undefined|"fault">=>{
  if(left>0){left--;faulted++;return"fault";}
  return{version:2,waves:manifests.map(manifest=>({id:manifest.head.id,createdMs:manifest.head.createdMs,units:manifest.units.length}))};
 };
 return{pointer,manifest:async id=>manifests.find(manifest=>manifest.head.id===id),faulted:()=>faulted};
}

export type SimulatedChildV1=Readonly<{pid:number;stdout:AsyncIterable<Uint8Array>;stdin:{write(text:string):number;flush():void};exited:Promise<number>;signalCode:string|null;kill(signal?:string):void;unref():void}>;

/** 🎭️ The child processes of a pool in one process on the virtual clock: each reads the wave the supervisor wrote for it, pulls its owners from the shared claim table one at a time (an owner takes `burn` virtual milliseconds), speaks the line protocol of a real child (`ready`, `beat`, `done`, `end`), ends after the owner in hand when it is told to drain (exit 78), ends when the wave is stored by somebody (exit 0) and ends at once when it is killed; no process, no module of the checkout and no host timer takes part, so what a test asserts is the state machine of the supervisor alone. */
export function simulatedChildrenV1(world:Readonly<{clock:VirtualClockV1;table:OwnerPoolClaimTableV1;burn:number;pids?:{next:number};rss?:Readonly<{loaded:number;working:number}>}>){
 const pids=world.pids??{next:2**30},counter:OwnerPoolClaimCountV1={asked:0,inflight:0,widest:0},started:number[]=[],size=world.rss??{loaded:100,working:100},fast={...P,claimWindowMaximum:P.claimWindow,doneStoredMinimum:12,sweepPollMilliseconds:5,heldRetryMilliseconds:60,faultRetryMilliseconds:60};
 const spawn=(command:readonly string[]):SimulatedChildV1=>{
  const args=JSON.parse(readFileSync(command[2]!,"utf8")) as {dir:string;registry?:string},pid=pids.next++,units=JSON.parse(readFileSync(join(args.dir,"units.json"),"utf8")) as {name:string}[];
  const queue:string[]=[],control=new AbortController();let wake:(()=>void)|undefined,closed=false,drained=false,killed=false,running=0,latest:unknown,finish:(code:number)=>void=()=>{};
  const exited=new Promise<number>(done=>{finish=done;});
  const emit=(line:Record<string,unknown>)=>{queue.push(JSON.stringify(line)+"\n");wake?.();};
  const stdout={async*[Symbol.asyncIterator](){for(;;){if(queue.length>0){yield new TextEncoder().encode(queue.shift()!);continue;}if(closed)return;await new Promise<void>(next=>{wake=next;});}}};
  const child:{signalCode:string|null}={signalCode:null};
  started.push(world.clock.now());
  void(async()=>{
   emit({t:"ready",pid,rss:size.loaded,units:units.length});
   const beating=(async()=>{while(!closed&&!killed){await world.clock.sleep(P.beatMilliseconds,control.signal);if(!closed&&!killed)emit({t:"beat",rss:running>0?size.working:size.loaded,running,stats:latest});}})();
   const stats=await pullOwnerPoolV1<{name:string}>({units:()=>units,puller:`simulated:${pid}`,policy:fast,slots:()=>1,signal:control.signal,stop:()=>drained,now:world.clock.now,sleep:world.clock.sleep,claim:memoryClaimV1(world.table,counter,world.clock.sleep),run:async()=>{await world.clock.sleep(world.burn,control.signal);return!killed;},busy:count=>{running=count;},progress:progress=>{latest={...progress};},done:(unit,ok,milliseconds)=>emit({t:"done",name:unit.name,ok,milliseconds,rss:size.working})});
   if(!killed)emit({t:"end",reason:drained?"drained":"finished",stats,rss:size.loaded});
   closed=true;wake?.();await beating;
   if(args.registry!==undefined)rmSync(join(args.registry,pid+".json"),{force:true});
   finish(killed?137:drained?78:0);
  })();
  return{pid,stdout,stdin:{write:text=>{if(text.includes("drain"))drained=true;return text.length;},flush:()=>undefined},exited,get signalCode(){return child.signalCode;},kill:()=>{if(killed)return;killed=true;child.signalCode="SIGKILL";control.abort();closed=true;wake?.();},unref:()=>undefined};
 };
 return{spawn,counter,started};
}

import type {HostScheduleV1} from "../../🎫️gate/📋️contract/🟦️.ts";

/** ⏱️ A manual schedule for tests: virtual time moves only by `step`, which fires the due timers and resolves the due delays; `drive` steps it until a promise settles, yielding a macrotask between steps so file reads and lazy imports can finish. No real timer is involved.
 * @see ../../🎫️gate/⏱️schedule/🟦️.ts `realHostScheduleV1` */
export const manualHostScheduleV1=(tick=1,start=Date.now())=>{
 let time=start;const timers=new Set<{next:number;period?:number;run:()=>void}>();
 const add=(run:()=>void,after:number,period?:number)=>{const timer={next:time+after,period,run};timers.add(timer);return()=>{timers.delete(timer);};};
 const schedule:HostScheduleV1={
  now:()=>time,
  every:(run,milliseconds)=>add(run,milliseconds,milliseconds),
  after:(run,milliseconds)=>add(run,milliseconds),
  delay:(milliseconds,signal)=>new Promise<void>((resolve,reject)=>{
   const stop=add(()=>{signal.removeEventListener("abort",abort);resolve();},milliseconds),abort=()=>{stop();reject(signal.reason);};
   if(signal.aborted)abort();else signal.addEventListener("abort",abort,{once:true});
  }),
 };
 const step=():void=>{time+=tick;for(const timer of [...timers]){if(!timers.has(timer)||timer.next>time)continue;if(timer.period===undefined)timers.delete(timer);else timer.next=time+timer.period;timer.run();}};
 const drive=async<T>(promise:Promise<T>,steps=100000):Promise<T>=>{
  let done=false,value:T|undefined,failure:unknown,failed=false;
  promise.then(result=>{done=true;value=result;},error=>{done=true;failed=true;failure=error;});
  for(let turn=0;turn<steps&&!done;turn++){step();await new Promise<void>(next=>setImmediate(next));}
  if(!done)throw Error(`not settled after ${steps} steps`);
  if(failed)throw failure;
  return value as T;
 };
 return{schedule,step,drive,now:schedule.now};
};

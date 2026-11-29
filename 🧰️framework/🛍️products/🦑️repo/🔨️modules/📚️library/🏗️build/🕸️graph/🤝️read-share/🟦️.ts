import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🤝️ The declared numbers of a shared read: how long a read of a split command is kept and how many are kept at most. See `./🧬️schema/🔣️.json`. */
export const READ_SHARE_POLICY_V1=Object.freeze({...schema.definitions.Policy.const});

/** 🔑️ The fields of a read key in order, as declared. */
export const READ_KEY_FIELDS_V1:readonly string[]=Object.freeze([...schema.definitions.Key.const]);

/** 🔑️ The key of a read: the declared fields of the plan in the declared order, a missing field is null, so two plans share exactly when everything the read depends on is equal. */
export function readKeyV1(fields:Readonly<Record<string,unknown>>):string{return JSON.stringify(READ_KEY_FIELDS_V1.map(name=>fields[name]??null));}

/** 🌐️ A text of the shared read in English and German in one line. */
export function readShareTextV1(key:keyof typeof schema.definitions.Texts.const.en,fields:Readonly<Record<string,string>>={}):string{
 const fill=(language:"en"|"de"):string=>schema.definitions.Texts.const[language][key].replace(/\{(\w+)\}/gu,(_all,name:string)=>fields[name]??"");
 return `${fill("en")} / ${fill("de")}`;
}

/** 🙋️ One waiter of a read: its own cancellation, where it wants progress and whether it wants the slice report. */
export type ReadWaiterV1=Readonly<{signal?:AbortSignal;onProgress?:(...frame:readonly unknown[])=>unknown;wantsReport?:()=>boolean}>;

/** 🧰️ What the one running read gets: a signal that aborts when its last waiter left, the progress that reaches every waiter (a waiter that joins late first receives the last frame) and whether any waiter wants the report. */
export type ReadContextV1=Readonly<{signal:AbortSignal;progress:(...frame:readonly unknown[])=>Promise<void>;wantsReport:()=>boolean}>;

/** 📊️ What a share counted: reads started, waiters that joined a running read, waiters that reused a kept read, reads stopped because nobody waited, reads in flight and kept. */
export type ReadShareStatsV1=Readonly<{reads:number;joined:number;reused:number;abandoned:number;inFlight:number;retained:number}>;

type Entry<T>={controller:AbortController;waiters:Set<ReadWaiterV1>;last?:readonly unknown[];settled:Promise<T>};

/** 🤝️ Shares reads between concurrent waiters: `run(key,waiter,read)` starts `read` for the first waiter of a key and joins every later waiter of that key to it. The read is cancelled when its last waiter cancels; a waiter that cancels alone leaves alone (its promise rejects with its own reason). A failed read rejects every waiter and is not kept. With `retain`, a successful read is kept for that many milliseconds and answered to later waiters of the key (`reused`).
 * @see ./🧪️tests/🟦️.ts */
export function createReadShareV1<T>(options:Readonly<{retainMilliseconds?:number;maximumRetained?:number;now?:()=>number}>={}){
 const flight=new Map<string,Entry<T>>(),kept=new Map<string,{value:T;until:number}>(),now=options.now??Date.now,maximum=options.maximumRetained??READ_SHARE_POLICY_V1.maximumRetained;
 let reads=0,joined=0,reused=0,abandoned=0;
 const sweep=():void=>{const at=now();for(const [key,row] of kept)if(row.until<=at)kept.delete(key);while(kept.size>maximum)kept.delete(kept.keys().next().value as string);};
 const start=(key:string,read:(context:ReadContextV1)=>Promise<T>,retain:boolean):Entry<T>=>{
  const controller=new AbortController(),waiters=new Set<ReadWaiterV1>(),entry={controller,waiters} as Entry<T>;
  const progress=async(...frame:readonly unknown[]):Promise<void>=>{entry.last=frame;await Promise.all([...waiters].map(async waiter=>{try{await waiter.onProgress?.(...frame);}catch{}}));};
  const context:ReadContextV1={signal:controller.signal,progress,wantsReport:()=>[...waiters].some(waiter=>waiter.wantsReport?.()===true)};
  reads++;
  entry.settled=(async()=>{try{await null;const value=await read(context);if(retain&&flight.get(key)===entry){kept.set(key,{value,until:now()+(options.retainMilliseconds??READ_SHARE_POLICY_V1.retainMilliseconds)});sweep();}return value;}finally{if(flight.get(key)===entry)flight.delete(key);}})();
  entry.settled.catch(()=>undefined);
  flight.set(key,entry);
  return entry;
 };
 return Object.freeze({
  run(key:string,waiter:ReadWaiterV1,read:(context:ReadContextV1)=>Promise<T>,keep:boolean=false):Promise<Readonly<{value:T;shared:boolean}>>{
   sweep();
   const have=kept.get(key);
   if(have!==undefined){reused++;return waiter.signal?.aborted===true?Promise.reject(waiter.signal.reason??new Error("aborted")):Promise.resolve({value:have.value,shared:true});}
   let entry=flight.get(key);const shared=entry!==undefined;
   if(entry===undefined)entry=start(key,read,keep);else joined++;
   const joinedEntry=entry;
   joinedEntry.waiters.add(waiter);
   if(shared&&joinedEntry.last!==undefined)void Promise.resolve().then(()=>waiter.onProgress?.(...joinedEntry.last!)).catch(()=>undefined);
   return new Promise((resolve,reject)=>{
    let done=false;
    const leave=():void=>{
     if(done)return;done=true;waiter.signal?.removeEventListener("abort",gone);
     joinedEntry.waiters.delete(waiter);
     if(joinedEntry.waiters.size===0&&flight.get(key)===joinedEntry){flight.delete(key);abandoned++;joinedEntry.controller.abort(Object.assign(new Error(readShareTextV1("abandoned")),{code:"abandoned"}));}
    };
    const gone=():void=>{if(done)return;leave();reject(waiter.signal!.reason??new Error("aborted"));};
    if(waiter.signal?.aborted===true){gone();return;}
    waiter.signal?.addEventListener("abort",gone,{once:true});
    joinedEntry.settled.then(value=>{if(done)return;leave();resolve({value,shared});},error=>{if(done)return;done=true;waiter.signal?.removeEventListener("abort",gone);joinedEntry.waiters.delete(waiter);reject(error);});
   });
  },
  stats():ReadShareStatsV1{sweep();return{reads,joined,reused,abandoned,inFlight:flight.size,retained:kept.size};},
 });
}

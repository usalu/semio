import{refuseCachingV1,sayCachingV1}from"../../../../../../../📖️texts/🟦️.ts";
import policy from"./🔣️.json"with{type:"json"};

/** 🤝️ The effects of one shared preparation followed by one short exclusive commit; a law replaces them with a virtual clock and a virtual lease. */
export type SharedCommitPortsV1<S>=Readonly<{
 what:string;
 fingerprint():Promise<Readonly<Record<string,string>>>|Readonly<Record<string,string>>;
 prepare(keys:readonly string[],staged:S|undefined,check:()=>void):Promise<S>;
 exclusive<T>(window:()=>Promise<T>):Promise<T>;
 commit(staged:S,window:Readonly<{check():void}>):Promise<void>;
 publish(phase:keyof typeof policy.phases,mode:"shared"|"exclusive"):Promise<void>|void;
 now():number;
 check():void;
}>;

/** 🧾️ What one shared-preparation commit did: the rounds it needed, the keys each re-staging redid and how long the exclusive window was open. */
export type SharedCommitResultV1=Readonly<{rounds:number;restaged:readonly(readonly string[])[];exclusiveMilliseconds:number}>;

/** 🔎️ The keys whose fingerprint differs between two observations, sorted. */
export function sharedCommitDeltaV1(before:Readonly<Record<string,string>>,after:Readonly<Record<string,string>>):readonly string[]{return Object.freeze([...new Set([...Object.keys(before),...Object.keys(after)])].filter(key=>before[key]!==after[key]).sort());}

/** 🤝️ Prepares everything under shared access, then takes the exclusive lease only to re-validate the fingerprint and commit atomically; a moved key is re-staged alone under shared access and the commit is tried again, at most `maximumRestages` times, and the exclusive window is bounded to `maximumExclusiveMilliseconds`. */
export async function sharedPreparationExclusiveCommitV1<S>(ports:SharedCommitPortsV1<S>):Promise<SharedCommitResultV1>{
 const limit=policy.maximumRestages,bound=policy.maximumExclusiveMilliseconds,restaged:string[][]=[];
 let observed=await ports.fingerprint(),keys=Object.keys(observed).sort();
 await ports.publish("preparing-shared",policy.phases["preparing-shared"] as "shared");sayCachingV1("shared-commit.preparing",{what:ports.what,keys:keys.length});
 let staged=await ports.prepare(keys,undefined,ports.check);ports.check();
 for(let round=1;;round++){
  const outcome=await ports.exclusive(async()=>{
   const started=ports.now();await ports.publish("committing-exclusive",policy.phases["committing-exclusive"] as "exclusive");
   const current=await ports.fingerprint(),delta=sharedCommitDeltaV1(observed,current);
   if(delta.length)return Object.freeze({committed:false as const,delta,current});
   sayCachingV1("shared-commit.committing",{what:ports.what,seconds:Math.round(bound/1000)});
   const window=Object.freeze({check:()=>{if(ports.now()-started>bound)throw refuseCachingV1("timeout","shared-commit.window-exceeded",{what:ports.what,seconds:Math.round((ports.now()-started)/1000),limit:Math.round(bound/1000)});}});
   await ports.commit(staged,window);window.check();
   return Object.freeze({committed:true as const,milliseconds:ports.now()-started});
  });
  if(outcome.committed)return Object.freeze({rounds:round,restaged:Object.freeze(restaged.map(row=>Object.freeze(row))),exclusiveMilliseconds:outcome.milliseconds});
  if(round>limit)throw refuseCachingV1("stale","shared-commit.conflict",{what:ports.what,attempts:round});
  restaged.push([...outcome.delta]);sayCachingV1("shared-commit.restaging",{what:ports.what,keys:outcome.delta.length,attempt:round,limit});
  await ports.publish("restaging-shared",policy.phases["restaging-shared"] as "shared");
  staged=await ports.prepare(outcome.delta,staged,ports.check);ports.check();observed=outcome.current;
 }
}

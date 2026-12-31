/** 📣️ One operation of a requester that found no room, as the scheduler remembers it: who asked, when it was last seen and the machine it is pinned to (none when any compatible worker may take it). */
export type DemandEntryV1=Readonly<{key:string;requester:string;atMs:number;pin?:string}>;

/** 🕰️ One operation that waits in the scheduler queue: who asked, the machine it is pinned to, and the workers (by origin) that may take it. */
export type DemandQueuedV1=Readonly<{requester?:string;pin?:string;eligible:ReadonlySet<string>|readonly string[]}>;

/** 📣️ What wants one worker: queued operations it may take, operations pinned to it (queued or declined) and declined operations it could have taken. */
export type DemandCountsV1=Readonly<{queued:number;pinned:number;declined:number}>;

/** 🧮️ What wants the worker of `origin` at `nowMs`: a queued operation pinned to it counts as pinned, a queued operation without a pin that it is eligible for (never its own requester) as queued; a declined operation younger than `windowMilliseconds` pinned to it counts as pinned, one without a pin from another machine as declined. A pure function that every language ports as written.
 * @see ./🧪️tests/🔣️.json */
export function remoteDemandOfV1(origin:string,input:Readonly<{nowMs:number;windowMilliseconds:number;declined:readonly DemandEntryV1[];queued:readonly DemandQueuedV1[]}>):DemandCountsV1{
 let queued=0,pinned=0,declined=0;
 for(const row of input.queued){
  if(row.requester===origin)continue;
  if(row.pin!==undefined){if(row.pin===origin)pinned++;continue;}
  if(Array.isArray(row.eligible)?row.eligible.includes(origin):(row.eligible as ReadonlySet<string>).has(origin))queued++;
 }
 for(const row of input.declined){
  if(input.nowMs-row.atMs<0||input.nowMs-row.atMs>input.windowMilliseconds||row.requester===origin)continue;
  if(row.pin!==undefined){if(row.pin===origin)pinned++;continue;}
  declined++;
 }
 return Object.freeze({queued,pinned,declined});
}

/** 🧾️ The declined operations of the scheduler: one entry per requester and operation (a retry renews it), at most `maximumEntries` (the oldest go first), forgotten when the requester's operation is queued after all. */
export class DemandLedgerV1{
 private readonly rows=new Map<string,DemandEntryV1>();
 private readonly windowMilliseconds:number;
 private readonly maximumEntries:number;
 constructor(windowMilliseconds:number,maximumEntries:number){
  this.windowMilliseconds=windowMilliseconds;
  this.maximumEntries=maximumEntries;
 }

 /** 📝️ Remembers that `operation` of `requester` found no room at `nowMs`; a repeat renews the entry. */
 record(requester:string,operation:string,nowMs:number,pin?:string):void{
  const key=`${requester}|${operation}`;
  this.rows.delete(key);
  this.rows.set(key,Object.freeze({key,requester,atMs:nowMs,...pin===undefined?{}:{pin}}));
  while(this.rows.size>this.maximumEntries){const oldest=this.rows.keys().next().value;if(oldest===undefined)break;this.rows.delete(oldest);}
 }

 /** ✅️ An operation of `requester` (pinned to `pin` or not) was queued: what it declined before is served, so its entries go. */
 settle(requester:string,pin?:string):void{
  for(const [key,row] of this.rows)if(row.requester===requester&&row.pin===pin)this.rows.delete(key);
 }

 /** 📖️ The entries still inside the window at `nowMs`; the older ones are dropped. */
 live(nowMs:number):readonly DemandEntryV1[]{
  for(const [key,row] of this.rows)if(nowMs-row.atMs>this.windowMilliseconds||nowMs-row.atMs<0)this.rows.delete(key);
  return[...this.rows.values()];
 }

 /** 🔢️ The window of the ledger in milliseconds. */
 get window():number{return this.windowMilliseconds;}
}

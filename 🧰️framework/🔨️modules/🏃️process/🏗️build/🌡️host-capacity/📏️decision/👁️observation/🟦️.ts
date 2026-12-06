/** 📏️ Single physical memory credit for observations of one known process tree. */
import type {HostGrantV1} from "../🟦️.ts";

export type ObservedTreeV1=Readonly<{pid:number;startMs:number;bootAtMs:number;megabytes:number;scope:string}>;
type ObservationRowV1=Pick<HostGrantV1,"observedMegabytes">&Partial<Pick<HostGrantV1,"pid"|"startMs"|"bootAtMs"|"observedTree"|"foreign">>;

/** 🧷️ Identifies a measured tree only when its proof belongs to this live grant. */
export function observedTreeKeyV1(row:ObservationRowV1):string|undefined{
 const sample=row.observedTree;
 if(sample===undefined||row.foreign!==undefined||!Number.isSafeInteger(sample.pid)||sample.pid<=0||!Number.isSafeInteger(sample.startMs)||sample.startMs<=0||!Number.isSafeInteger(sample.bootAtMs)||sample.bootAtMs<=0||!Number.isSafeInteger(sample.megabytes)||sample.megabytes<0||!/^[a-f0-9]{64}$/u.test(sample.scope)||sample.pid!==row.pid||sample.startMs!==row.startMs||sample.bootAtMs!==row.bootAtMs||sample.megabytes!==row.observedMegabytes)return undefined;
 return `${sample.bootAtMs}:${sample.pid}:${sample.startMs}:${sample.scope}`;
}

/** 🪪️ A coherent sidecar may carry a newer or older heartbeat than the main grant row. */
export function ownsObservedTreeV1(row:Pick<HostGrantV1,"pid"|"bootAtMs"|"startMs">,sample:ObservedTreeV1):boolean{
 return sample.pid===row.pid&&sample.startMs===row.startMs&&sample.bootAtMs===row.bootAtMs;
}

/** 🧮️ Totals resident memory, taking the largest sample for each independently proved tree. */
export function observedTreeTotalsV1<T extends ObservationRowV1>(rows:readonly T[],unknown:(row:T)=>number=()=>0):number{
 let independent=0;
 const trees=new Map<string,number>();
 for(const row of rows){
  const key=observedTreeKeyV1(row),measured=row.observedMegabytes;
  if(key===undefined||measured===null)independent+=measured??unknown(row);
  else trees.set(key,Math.max(measured,trees.get(key)??0));
 }
 return independent+[...trees.values()].reduce((sum,amount)=>sum+amount,0);
}

/** 💳️ Allocates the one resident footprint to independent bookings, in grant ID order. */
export function observedTreeCreditsV1(rows:readonly HostGrantV1[],booking:(row:HostGrantV1)=>number):Map<HostGrantV1,number>{
 const trees=new Map<string,HostGrantV1[]>(),credits=new Map<HostGrantV1,number>();
 for(const row of rows){
  const key=observedTreeKeyV1(row);
  if(key===undefined)continue;
  const group=trees.get(key);
  if(group===undefined)trees.set(key,[row]);else group.push(row);
 }
 for(const group of trees.values()){
  if(group.length<2)continue;
  let left=group.reduce((peak,row)=>Math.max(peak,row.observedMegabytes??0),0);
  group.sort((a,b)=>a.id<b.id?-1:a.id>b.id?1:0);
  for(const row of group){
   const credit=Math.min(left,booking(row));
   credits.set(row,credit);
   left-=credit;
  }
  const first=group[0]!;
  credits.set(first,credits.get(first)!+left);
 }
 return credits;
}

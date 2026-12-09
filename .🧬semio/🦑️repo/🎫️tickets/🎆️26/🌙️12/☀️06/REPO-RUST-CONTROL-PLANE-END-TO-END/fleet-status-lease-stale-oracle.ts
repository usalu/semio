import {leaseHolderStateV1,type LeaseImplementationV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📈️standing/🟦️.ts";
import {writeFileSync} from "node:fs";

let seed=Number(process.argv[3]??11);
const random=():number=>{seed=(seed*1664525+1013904223)>>>0;return seed/2**32;},pick=<T>(items:readonly T[]):T=>items[Math.floor(random()*items.length)]!,chance=(p:number):boolean=>random()<p;
const now=1_800_000_000_000,bound=["format","graph","tools"],ids=["format","graph","tools","other"];
const implementation=(index:number):LeaseImplementationV1=>{
 const components=Object.fromEntries(ids.filter(()=>chance(0.8)).map(id=>[id,pick(["a","a","b"])]));
 return {digest:"d"+index,loadedAtMs:now-pick([1000,5000,5000,9000,20000]),components};
};
const scenario=()=>{
 const entries=Array.from({length:1+Math.floor(random()*4)},(_,index)=>({pid:100+index,standing:{implementation:implementation(index),progressAtMs:now-pick([1000,1000,60_000,100_000_000])}}));
 const newest=entries.map(entry=>entry.standing.implementation).filter(row=>Object.keys(row.components).length>0).sort((left,right)=>right.loadedAtMs-left.loadedAtMs)[0];
 const holder=entries[0]!,state=leaseHolderStateV1({nowMs:now,holdSinceMs:now-200_000_000,resource:"lease/x",standing:holder.standing as never,...newest?{waiter:newest}:{},bound});
 return {now,entries,bound,expected:{state:state.state,...state.state==="stale"?{staleIds:state.staleIds}:{}}};
};
const cases=Array.from({length:Number(process.argv[4]??120)},scenario);
writeFileSync(process.argv[2]!,JSON.stringify({version:1,cases})+"\n");
console.log("cases",cases.length,[...new Set(cases.map(row=>row.expected.state))]);

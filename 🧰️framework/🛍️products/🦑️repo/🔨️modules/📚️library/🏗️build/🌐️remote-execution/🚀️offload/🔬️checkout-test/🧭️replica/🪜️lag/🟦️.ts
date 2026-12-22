import rules from "./🔣️.json" with {type:"json"};
import {CHECKOUT_TEST_POLICY_V1,checkoutTestCoversV1,type CheckoutTestCutV1} from "../../📐️policy/🟦️.ts";

/** 📜️ What a machine attests about its replica: the cursors it has applied per origin and when it wrote them (`wallMs`). */
export type PeerReplicaV1=Readonly<{cursors?:CheckoutTestCutV1;wallMs:number}>;

/** 🧭️ Where a worker's replica stands against the cut of a request: it `covers` it, it is `behind` (the origins named), or nothing certain is known (`unknown`: no attestation, none fresh enough, or no cut on this side). */
export type PeerLagV1=Readonly<{verdict:"covers"|"behind"|"unknown";reason:"covers"|"behind"|"stale"|"none"|"unneeded";behind:readonly string[];ageSeconds:number|null;en:string;de:string}>;

const cursor=(row:Readonly<{segment:number;bytes:number}>|undefined,language:"en"|"de"):string=>row===undefined?rules.messages[language].absent:`${row.segment}:${row.bytes}`;
const fill=(text:string,values:Readonly<Record<string,string|number>>):string=>text.replace(/\{(\w+)\}/gu,(_,key:string)=>String(values[key]??"?"));

/** 🪜️ Whether the replica of a worker already holds the cut a request carries, read from the attestation the worker publishes in the fleet store (the same cut `awaitCheckoutRevisionV1` compares after the worker took the job). Only a fresh attestation that shows a missing cursor says `behind`; a missing, stale or cut-less one says `unknown`, never `behind`, so a worker whose attestation is late is ordered, not excluded. Pure.
 * @see ../🪪️eligibility/🟦️.ts
 * @see ./🐍️.py the independent reading of the same rule
 * @see ./🔣️.json */
export function checkoutPeerLagV1(origin:string,need:CheckoutTestCutV1|undefined,peer:PeerReplicaV1|undefined,nowMs:number):PeerLagV1{
 const wait=Math.round(CHECKOUT_TEST_POLICY_V1.wait.replicaMilliseconds/1000),maximum=rules.maximumAttestationAgeSeconds;
 const say=(reason:PeerLagV1["reason"],verdict:PeerLagV1["verdict"],ageSeconds:number|null,lag:readonly string[]=[]):PeerLagV1=>{
  const out=(language:"en"|"de"):string=>{
   const rows=lag.slice(0,rules.maximumRows).map(name=>fill(rules.messages[language].row,{origin:name,need:cursor(need?.[name],language),have:cursor(peer?.cursors?.[name],language)})).join(", ");
   return fill(rules.messages[language][reason],{origin,age:ageSeconds??"?",maximum,rows,wait});
  };
  return Object.freeze({verdict,reason,behind:lag,ageSeconds,en:out("en"),de:out("de")});
 };
 if(need===undefined)return say("unneeded","unknown",null);
 if(peer===undefined||peer.cursors===undefined)return say("none","unknown",null);
 const age=Math.max(0,Math.floor((nowMs-peer.wallMs)/1000));
 if(age>maximum)return say("stale","unknown",age);
 const covered=checkoutTestCoversV1(need,peer.cursors);
 return covered.covered?say("covers","covers",age):say("behind","behind",age,covered.behind);
}

/** 🔢️ The candidates in the order they are tried: those that cover the cut first, those whose position is unknown next, those that are behind last; the order the caller gave (load, claim) is kept inside each group. A worker that is behind stays a candidate: it may catch up before the job reaches it. Pure.
 * @see ./🐍️.py */
export function orderPeersByLagV1<T extends Readonly<{origin:string}>>(items:readonly T[],lag:ReadonlyMap<string,PeerLagV1>):readonly T[]{
 const rank=(item:T):number=>rules.order.indexOf(lag.get(item.origin)?.verdict??"unknown");
 return items.map((item,index)=>({item,index})).sort((left,right)=>rank(left.item)-rank(right.item)||left.index-right.index).map(row=>row.item);
}

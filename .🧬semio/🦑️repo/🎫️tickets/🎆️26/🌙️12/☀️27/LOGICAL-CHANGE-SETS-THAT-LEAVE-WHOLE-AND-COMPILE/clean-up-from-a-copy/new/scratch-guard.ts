import type {FleetCollectCollectorV1} from "../🟦️.ts";
import {scratchCheckoutReasonV1,scratchCheckoutTextV1,type ScratchCheckoutFactsV1} from "../../🧹️cache-gc/🧱️scratch-checkout/🟦️.ts";
import {recordCollectorRemovalsV1} from "../../🧹️cache-gc/📒️journal/🟦️.ts";

/** 🧱️ The collectors a worker may run from this checkout: from a copy every one is a dry run that says so in one line and reports nothing as removed; from a real one what each removes is written to the collector journal. */
export function guardedFleetCollectorsV1(root:string,environment:ScratchCheckoutFactsV1["environment"],collectors:Readonly<Partial<Record<string,FleetCollectCollectorV1>>>,say:(line:string)=>void,ports:Readonly<{temporary?:readonly string[];home?:string;record?:typeof recordCollectorRemovalsV1}>={}):Readonly<Partial<Record<string,FleetCollectCollectorV1>>>{
 const reason=scratchCheckoutReasonV1({workspace:root,environment,...ports.temporary===undefined?{}:{temporary:ports.temporary},...ports.home===undefined?{}:{home:ports.home}});
 return Object.freeze(Object.fromEntries(Object.entries(collectors).map(([name,collect])=>[name,(async input=>{
  if(reason===undefined){
   const done=await collect!(input);
   if(!input.dryRun)(ports.record??recordCollectorRemovalsV1)(root,(done.items??[]).map(item=>({path:item.path,bytes:item.bytes,area:name,why:item.reason})),environment);
   return done;
  }
  say((["en","de"] as const).map(language=>scratchCheckoutTextV1(language,"dryRun",reason,{class:name})).join(" / "));
  const planned=await collect!({...input,dryRun:true});
  return{bytes:0,kept:[{reason:"scratch-checkout-dry-run",count:planned.items?.length??0,bytes:planned.bytes}]};
 }) satisfies FleetCollectCollectorV1])));
}

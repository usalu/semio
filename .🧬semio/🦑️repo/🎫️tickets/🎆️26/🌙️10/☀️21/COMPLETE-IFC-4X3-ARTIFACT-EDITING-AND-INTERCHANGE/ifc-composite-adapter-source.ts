/** 🧵 Virtual edition adapter: decode and own the same source before neutral admission. */
export const compositeAdapterSource=String.raw`import {Ifc4NameOwner} from "../../../../4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts";
import {Ifc4GeometryGraph} from "../../../../4️⃣4/🪆️subsets/✳️any/🧬️schema/📐️geometry/📖️reader/🟦️.ts";
import {decodeIfc2x3} from "../../../../🔖️2x3/🪆️subsets/🧱️base/🚪️io/🟦️.ts";
import {Ifc2x3NameOwner} from "../../../../🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts";
import {Ifc2x3GeometryGraph} from "../../../../🔖️2x3/🪆️subsets/🧱️base/🧬️schema/📐️geometry/📖️reader/🟦️.ts";
import {admitOwnedComposite} from "../../../../../📐️geometry/ifc-owned-composite-proof.ts";
type Options={signal?:AbortSignal;progress?:(p:{phase:string;completed:number;total:number})=>void;decodeProgress?:(work:number,budget:number)=>void;yieldNow?:()=>Promise<void>};
/** 🪪 Open the actual source and bind one neutral proof to its returned model. */
export async function openOwnedCardinalEvidence(source:string,edition:'IFC4'|'IFC2X3',_pairs:undefined,control:Options={}){
 const decode={progress:(work:number,budget:number)=>{control.signal?.throwIfAborted();control.decodeProgress?.(work,budget);return true;}};
 const opened=edition==='IFC4'?Ifc4NameOwner.openSource(source,decode):(()=>{const model=decodeIfc2x3(source,decode);return {model,owner:new Ifc2x3NameOwner(model)}})(),{model,owner}=opened;
 const graph=edition==='IFC4'?new Ifc4GeometryGraph(model as ReturnType<typeof Ifc4NameOwner.openSource>['model']):new Ifc2x3GeometryGraph((model as ReturnType<typeof decodeIfc2x3>).document);
 if(source.length>1_000_000)return {...opened,graph,capability:undefined};
 const evidence=await admitOwnedComposite(source,graph as unknown as Parameters<typeof admitOwnedComposite>[1],owner,control);return {...opened,graph,capability:evidence.capability};
}
`;

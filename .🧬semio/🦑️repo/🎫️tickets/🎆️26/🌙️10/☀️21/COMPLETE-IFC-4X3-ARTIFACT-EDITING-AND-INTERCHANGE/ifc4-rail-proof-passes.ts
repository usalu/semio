/** 🏎️ Reuses the current IFC4 source proof without changing the owner fence. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {dirname, resolve} from "node:path";
import {railOwnerPath} from "./ifc4-rail-depth-transport.ts";

export const wallQuantityProofPath=resolve(dirname(railOwnerPath),"wall-quantity-depth.ts");

function replace(source:string,before:string,after:string,occurrences=1):string {
  assert.equal(source.split(before).length-1,occurrences,before);
  return source.replaceAll(before,()=>after);
}

/** 🪶 Transforms the exact proof and owner while preserving source identity and publication checks. */
export function railPassUpdates(base:ReadonlyMap<string,string>=new Map()):Map<string,string> {
  const updates=new Map(base);
  const read=(file:string)=>updates.get(file)??readFileSync(file,"utf8");
  let proof=read(wallQuantityProofPath);
  proof=replace(proof,"return {solid:solid.id,representation:body.id,axis:axis.id,quantities,","return {sourceModel:model,solid:solid.id,representation:body.id,axis:axis.id,quantities,");
  proof=replace(proof,'return {before:source,after:splice(source,fields,"after"),fields,','return {sourceModel:proof.sourceModel,before:source,after:splice(source,fields,"after"),fields,');
  updates.set(wallQuantityProofPath,proof);

  let owner=read(railOwnerPath);
  owner=replace(owner,'if(source===undefined)throw Error("ifc.wall-depth.source");const parts:string[]=[],fields=', 'if(source===undefined)throw Error("ifc.wall-depth.source");if(this.#railSpans.size===0)return source;const parts:string[]=[],fields=');
  owner=replace(owner,'base=await planRailDepth(original,request.product,request.value,control);','base=source===original?p:await planRailDepth(original,request.product,request.value,control);');
  owner=replace(owner,'#railFence(snapshot:IfcSnapshot,source:string,ids:readonly bigint[],product:bigint){const reference=decodeIfc4(source),serialize=', '#railFence(snapshot:IfcSnapshot,reference:IfcSnapshot,ids:readonly bigint[],product:bigint){const serialize=');
  owner=replace(owner,'#railFence(snapshot,source,p.protectedIds,','#railFence(snapshot,p.sourceModel,p.protectedIds,',2);
  owner=replace(owner,'#railFence(captured,source,p.protectedIds,','#railFence(captured,p.sourceModel,p.protectedIds,');
  owner=replace(owner,'let railPlan:Awaited<ReturnType<typeof planRailDepth>>|undefined;try{const source=this.#railSource(),p=await planRailDepth(source,product,','let railPlan:Awaited<ReturnType<typeof planRailDepth>>|undefined;\n if(this.#source!==undefined&&this.#source.length<=100000&&captured.entities.find(e=>e.id===product)?.name==="IFCWALLSTANDARDCASE")try{const source=this.#railSource(),p=await planRailDepth(source,product,');
  updates.set(railOwnerPath,owner);
  return updates;
}

/** 🎨 Direct IFC surface styles indexed alongside the captured geometry graph. */
import type {IfcEntity,IfcValue} from "../../🧬️schema/📸️snapshot/🟦️.ts";
import {ifcNumber} from "../step.ts";
export type IfcRgba=[number,number,number,number];
export type IfcDirectStyle={kind:"none"}|{kind:"unsupported"}|{kind:"color";rgba:IfcRgba};
/** 🗂️ Collect only direct style and opening references while the source ID index is built. */
export class IfcDirectStyleIndex {
 readonly #items=new Map<bigint,IfcEntity[]>();
 readonly #colours=new Map<bigint,IfcEntity[]>();
 readonly #openingHosts=new Set<bigint>();
 observe(entity:IfcEntity):void {
  if(entity.name==="IFCSTYLEDITEM"&&entity.args[0]?.kind==="reference") {const id=entity.args[0].value,rows=this.#items.get(id);if(rows)rows.push(entity);else this.#items.set(id,[entity]);}
  if(entity.name==="IFCINDEXEDCOLOURMAP"&&entity.args[0]?.kind==="reference"){const id=entity.args[0].value,rows=this.#colours.get(id);if(rows)rows.push(entity);else this.#colours.set(id,[entity]);}
  if(entity.name==="IFCRELVOIDSELEMENT"&&entity.args[4]?.kind==="reference")this.#openingHosts.add(entity.args[4].value);
 }
 *indexedColoursFor(id:bigint):IterableIterator<IfcEntity>{yield* this.#colours.get(id)??[];}
 *styledItemsFor(id:bigint):IterableIterator<IfcEntity>{yield* this.#items.get(id)??[];}
 openingHost(id:bigint):boolean{return this.#openingHosts.has(id);}
 style(id:bigint,lookup:(id:bigint)=>IfcEntity|undefined):IfcDirectStyle {
  const rows=this.#items.get(id);if(!rows)return{kind:"none"};
  const one=(value:IfcValue|undefined):IfcEntity|undefined=>value?.kind==="reference"?lookup(value.value):undefined;
  const list=(value:IfcValue|undefined):IfcEntity|undefined=>value?.kind==="aggregate"&&value.value.length===1?one(value.value[0]):undefined;
  const simple=(row:IfcEntity|undefined,name:string,count:number)=>!!row&&row.name===name&&row.args.length===count&&!row.complex?.length;
  try {
   if(rows.length!==1||!simple(rows[0],"IFCSTYLEDITEM",3))return{kind:"unsupported"};
   const surface=list(rows[0]!.args[1]),side=surface?.args[1];if(!simple(surface,"IFCSURFACESTYLE",3)||side?.kind!=="enum"||side.value!=="BOTH")return{kind:"unsupported"};
   const shading=list(surface!.args[2]);if(!shading||!(simple(shading,"IFCSURFACESTYLESHADING",2)||simple(shading,"IFCSURFACESTYLERENDERING",9)))return{kind:"unsupported"};
   if(shading.name==="IFCSURFACESTYLERENDERING"&&(shading.args.slice(2,8).some(v=>v.kind!=="unset")||shading.args[8]?.kind!=="enum"))return{kind:"unsupported"};
   const color=one(shading.args[0]);if(!simple(color,"IFCCOLOURRGB",4))return{kind:"unsupported"};
   const rgb=color!.args.slice(1).map(ifcNumber),transparency=shading.args[1]?.kind==="unset"?0:ifcNumber(shading.args[1]);
   if([...rgb,transparency].some(v=>!Number.isFinite(v)||v<0||v>1))return{kind:"unsupported"};
   return{kind:"color",rgba:[rgb[0]!,rgb[1]!,rgb[2]!,1-transparency]};
  }catch{return{kind:"unsupported"};}
 }
}

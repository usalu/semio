/** 🎨️ Resolve source-ordered face colors without changing triangle ownership. */
import type {IfcEntity} from "../../🧬️schema/📸️snapshot/🟦️.ts";
import {IfcStepError,type IfcIoSteps} from "../control.ts";
import {ifcNumber} from "../step.ts";
import {ifcAggregate,type IfcGeometryGraph} from "../geometry.ts";
import {ifcGeometryEntity as exact,ifcGeometryFieldSteps as field} from "./source.ts";
import type {IfcRgba} from "./style.ts";
export type IfcIndexedFaceColours={kind:"none"}|{kind:"unsupported"}|{kind:"colors";faceRgba:IfcRgba[]};
/** 🧾️ Require a unique exact declaration and a bounded color per original triangle. */
export function* ifcIndexedFaceColoursSteps(graph:IfcGeometryGraph,item:IfcEntity,faces:number,maxValues:number,allowed:boolean):IfcIoSteps<IfcIndexedFaceColours>{
 const maps=graph.indexedColoursFor(item.id),first=maps.next();if(first.done)return{kind:"none"};
 if(!allowed||item.name!=="IFCTRIANGULATEDFACESET"||!maps.next().done)return{kind:"unsupported"};
 try{
  const map=first.value;exact(map,["IFCINDEXEDCOLOURMAP"]);
  const target=yield* field(graph,map,"IFCINDEXEDCOLOURMAP","MappedTo");if(target.kind!=="reference"||target.value!==item.id)return{kind:"unsupported"};
  const opacity=yield* field(graph,map,"IFCINDEXEDCOLOURMAP","Opacity"),alpha=opacity.kind==="unset"?1:ifcNumber(opacity);
  const palette=graph.ref(yield* field(graph,map,"IFCINDEXEDCOLOURMAP","Colours"));exact(palette,["IFCCOLOURRGBLIST"]);
  const colors=ifcAggregate(yield* field(graph,palette,"IFCCOLOURRGBLIST","ColourList")),indices=ifcAggregate(yield* field(graph,map,"IFCINDEXEDCOLOURMAP","ColourIndex"));
  if(!Number.isFinite(alpha)||alpha<0||alpha>1||!colors.length||indices.length!==faces||!Number.isSafeInteger(faces*4)||(faces+colors.length)*4>maxValues)return{kind:"unsupported"};
  const roster:IfcRgba[]=[];for(const color of colors){yield;const components=ifcAggregate(color);if(components.length!==3)return{kind:"unsupported"};const rgb=components.map(ifcNumber);if(rgb.some(n=>!Number.isFinite(n)||n<0||n>1))return{kind:"unsupported"};roster.push([rgb[0]!,rgb[1]!,rgb[2]!,alpha]);}
  const faceRgba:IfcRgba[]=[];for(const index of indices){yield;if(index.kind!=="integer"||index.value<1n||index.value>BigInt(roster.length))return{kind:"unsupported"};faceRgba.push([...roster[Number(index.value)-1]!] as IfcRgba);}
  return{kind:"colors",faceRgba};
 }catch(error){if(error instanceof IfcStepError)return{kind:"unsupported"};throw error;}
}

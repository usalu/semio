/** 🧵 Derives bounded occurrence paths from the exact native mapped-item cursor. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,relative,resolve,sep} from "node:path";
export const mappingPath=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry/mapping.ts");
const once=(s:string,a:string,b:string)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,()=>b)};
/** 🔒 Source-pinned virtual cursor retains each authored list position and nested map edge. */
export function occurrenceMappingSource(){
 let s=readFileSync(mappingPath,"utf8");assert.equal(createHash("sha256").update(s).digest("hex"),"fe312c50fb69d32f97ceba10e1cb654d6cffe12ef63bb9d66e21ff65e97e84a7");
 s=once(s,"interface Frame{items:readonly IfcValue[];index:number;world:IfcMatrix;mapping?:bigint}","export type IfcOccurrenceStep=Readonly<{itemId:bigint;itemIndex:number;mapId?:bigint;representationId?:bigint}>;\ninterface Frame{items:readonly IfcValue[];index:number;world:IfcMatrix;mapping?:bigint;path?:readonly IfcOccurrenceStep[]}");
 s=once(s,"this.#frames=[{items,index:0,world}];","this.#frames=[{items,index:0,world,path:Object.freeze([])}];");
 s=once(s,"*nextSteps():IfcIoSteps<{item:IfcEntity;world:IfcMatrix}|undefined>","*nextSteps():IfcIoSteps<{item:IfcEntity;world:IfcMatrix;path?:readonly IfcOccurrenceStep[]}|undefined>");
 s=once(s,"const item=this.graph.ref(frame.items[frame.index++]);if(item.name!=='IFCMAPPEDITEM')return{item,world:frame.world};","const itemIndex=frame.index,item=this.graph.ref(frame.items[frame.index++]);if(item.name!=='IFCMAPPEDITEM')return{item,world:frame.world,path:frame.path&&frame.path.length<32?Object.freeze([...frame.path,Object.freeze({itemId:item.id,itemIndex})]):undefined};");
 s=once(s,"this.#frames.push({items,index:0,world:matrix,mapping:item.id});","const path=frame.path&&frame.path.length<31?Object.freeze([...frame.path,Object.freeze({itemId:item.id,itemIndex,mapId:source.id,representationId:representation.id})]):undefined;this.#frames.push({items,index:0,world:matrix,mapping:item.id,path});");
 return s;
}

/** 🧪 Adds occurrence-local diagnostics to the exact native geometry publication seam. */
export function occurrenceGeometrySource(){
 const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry.ts");
 let s=readFileSync(path,"utf8");assert.equal(createHash("sha256").update(s).digest("hex"),"13029ed5bdae2a2e8efd71cc803671be48d33674055f7dc75ca7bb2514123be8");
 const helper=resolve(import.meta.dirname,"ifc-native-normal.ts"),spec=relative(dirname(path),helper).split(sep).join("/");
 s=once(s,'import {ifcMatrixOrientation} from "./orientation.ts";','import {ifcMatrixOrientation} from "./orientation.ts";\nimport {proveNormalFrameSteps,authoredNormalCorrespondenceSteps,recordNativeOccurrence} from '+JSON.stringify(spec)+';');
 s=once(s,"remainingValues-=values;meshes.push(currentStyle?{...mesh,rgba:currentStyle}:mesh);","remainingValues-=values;const published=currentStyle?{...mesh,rgba:currentStyle}:mesh;meshes.push(published);return published;");
 s=once(s,`          await publish({...mesh,...color.kind==="colors"?{faceRgba:color.faceRgba}:{},entityId:item.id,productId:product.id,name:ifcText(product.args[2])},frame,'represented');}`,`          const published=await publish({...mesh,...color.kind==="colors"?{faceRgba:color.faceRgba}:{},entityId:item.id,productId:product.id,name:ifcText(product.args[2])},frame,'represented');
          const normal=await runIfcIoSteps(proveNormalFrameSteps(published),control,"occurrence-normal");
          const sourceMatches=normal&&await runIfcIoSteps(authoredNormalCorrespondenceSteps(item,frame,published),control,"occurrence-source-normal");
          if(sourceMatches)recordNativeOccurrence(published,graph.snapshot,{productId:product.id,shapeId:shape.id,representationId:representation.id,representationIndex:ri,itemIndex:ii},represented.path,frame,scale,normal);}`);
 s+=`\n/** 🧪 Exposes the privately captured graph only to the ticket diagnostic test. */\nexport async function inspectTicketNativeOccurrence(snapshot:IfcSnapshot,control:IfcGeometryControl={}){const captured=captureIfcGeometryControl(control),scope=captureIfcIoControlScope(captured);const graph=(await scope.run(()=>IfcGeometryGraph.capture(snapshot,scope.control))).artifact;if(!graph)return;return{snapshot:graph.snapshot,geometry:await scope.run(()=>extractIfcGraphTriangles(graph,captured,scope))};}\n`;
 return s;
}

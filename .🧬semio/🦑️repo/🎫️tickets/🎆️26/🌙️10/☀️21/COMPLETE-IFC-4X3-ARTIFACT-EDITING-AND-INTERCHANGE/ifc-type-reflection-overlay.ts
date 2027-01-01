/** 🪞 Composes a ticket-only type triangulation correction over the exact source. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,relative,resolve,sep} from "node:path";
export const typePreviewPath=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/type-preview.ts");
const helper=resolve(import.meta.dirname,"ifc-type-corner-witness.ts");
const spec=relative(dirname(typePreviewPath),helper).split(sep).join("/");
const once=(text:string,before:string,after:string)=>{assert.equal(text.split(before).length,2,before);return text.replace(before,()=>after)};
/** 🔒 Applies the two corner permutation stages only to the triangulated type branch. */
export function typeReflectionSource(){
 let source=readFileSync(typePreviewPath,"utf8");assert.equal(createHash("sha256").update(source).digest("hex"),"de3c9194b405f11703142d3ecf6dfb917b1166736bc3a659ce1e182dbe90a8c2");
 source=once(source,'import {ifcMatrixOrientation} from "./orientation.ts";','import {ifcMatrixOrientation} from "./orientation.ts";\nimport {stageTypeCornerWitness,reverseTypeTriangleCorners,commitTypeCornerWitness,type IfcTypeCornerWitness} from '+JSON.stringify(spec)+';');
 source=once(source,'    let mesh:Pick<IfcTriangleMesh,"positions"|"indices"|"normals"|"normalIndices">;','    let mesh:Pick<IfcTriangleMesh,"positions"|"indices"|"normals"|"normalIndices">;\n    let cornerWitness:IfcTypeCornerWitness|undefined;');
 source=once(source,'     mesh=work.mesh();','     mesh=work.mesh();\n     const orientation=ifcMatrixOrientation(world);if(!orientation)throw new IfcStepError("geometry.placement","Finite nonsingular geometry frame required");\n     cornerWitness=await runIfcIoSteps(stageTypeCornerWitness(mesh,{typeId,mapId:map.id,itemId:item.id},orientation<0),control,"type-triangle-corners");\n     if(orientation<0)await runIfcIoSteps(reverseTypeTriangleCorners(mesh),control,"type-triangulation-orientation");');
 source=once(source,'remaining-=size;meshes.push({...mesh,entityId:item.id,typeId,mapId:map.id,mappingOrigin:origin,name:type.name});','remaining-=size;const published={...mesh,entityId:item.id,typeId,mapId:map.id,mappingOrigin:origin,name:type.name};commitTypeCornerWitness(published,cornerWitness);meshes.push(published);');
 return source;
}

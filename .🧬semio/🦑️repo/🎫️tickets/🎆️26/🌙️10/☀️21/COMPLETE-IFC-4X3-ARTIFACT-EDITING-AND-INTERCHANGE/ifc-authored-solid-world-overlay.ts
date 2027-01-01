/** 🌐 Applies the existing exclusive AdvancedBrep owner and world placement to a certified shell. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {exclusivePlanarWorldSource} from "./ifc-authored-box-exclusive-overlay.ts";
export const solidWorldPath=resolve(import.meta.dirname,"ifc-authored-solid-world.ts");

function once(text:string,before:string,after:string){
 assert.equal(text.split(before).length,2,before);
 return text.replace(before,()=>after);
}

/** 🔏 Requires complete authored shell proof before publishing any world-space triangles. */
export function authoredSolidWorldSource(){
 let text=exclusivePlanarWorldSource();
 text=once(text,'import { authoredPlanarMesh } from "./ifc-authored-planar-mesh.ts";','import { certifyIfcAuthoredClosedSolid } from "./ifc-authored-closed-solid.ts";');
 text=once(text,'; axes:{axis:number;transverse:number;plane:number}','');
 text=once(text,'readIfcAuthoredCapWorld(source: string, productId: bigint, faceId: bigint, options: Options)','readIfcAuthoredSolidWorld(source: string, productId: bigint, options: Options)');
 text=once(text,' || faceId <= 0n','');
 text=once(text,'if (faces.length > 64)','if (faces.length !== 6)');
 text=once(text,' || !identity.includes(faceId)','');
 text=once(text,'[productId, item.id, faceId]','[productId, representation.id, item.id, ...identity]');
 text=once(text,'  const localMesh=await authoredPlanarMesh(source,{face:faceId,...options.axes,signal});guard();\n  const cap={positions:localMesh.vertices,triangles:localMesh.triangles};','  const localMesh=await certifyIfcAuthoredClosedSolid(source,item.id,control);guard();\n  if(localMesh.shell!==shell.id||localMesh.faces.some((face,index)=>face!==identity[index]))throw Error("ifc.brep.solid-owner");\n  const cap={positions:localMesh.vertices,triangles:localMesh.triangles};');
 text=once(text,'product: productId, item: item.id, face: faceId, faceCount: faces.length,','product: productId, item: item.id, shell: shell.id, faceCount: faces.length,');
 text=once(text,'"diagnostic-neutral" as const','"declared-shell-neutral" as const');
 text=once(text,'Resolves one authored face as neutral diagnostic geometry without admitting its shell.','Projects the complete proved solid into the authored world coordinates.');
 return text;
}

import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const root = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any";
const { parseIfc4x3Step } = await import(pathToFileURL(resolve(root, "🚪️io/step.ts")).href);
const { extractIfc4x3Triangles } = await import(pathToFileURL(resolve(root, "🚪️io/geometry.ts")).href);
for (const name of ["column-extruded-solid","beam-revolved-solid","fixed-reference-swept-area-solid","reinforcing-stirrup","sectioned-solid-horizontal","cube-advanced-brep","slab-openings","polygonal-face-tessellation","grid-placement","tessellation-with-individual-colors"]) {
 try { const data=await readFile(resolve(root,"🧪️fixtures/official",name+".ifc"),"utf8"); const snapshot=await parseIfc4x3Step(data,{batchSize:4096}); const result=await extractIfc4x3Triangles(snapshot,{batchSize:4096}); console.log(JSON.stringify({name,entities:snapshot.entities.length,status:result.status,fidelity:result.fidelity,meshes:result.artifact?.length,triangles:result.artifact?.map((m:any)=>m.indices.length/3), meshInfo:result.artifact?.map((m:any)=>({id:m.entityId,rgba:m.rgba,keys:Object.keys(m)})),diagnostics:result.diagnostics},(_,v)=>typeof v==="bigint"?v.toString():v)); }
 catch(e) { console.log(JSON.stringify({name,error:String(e)})); }
}

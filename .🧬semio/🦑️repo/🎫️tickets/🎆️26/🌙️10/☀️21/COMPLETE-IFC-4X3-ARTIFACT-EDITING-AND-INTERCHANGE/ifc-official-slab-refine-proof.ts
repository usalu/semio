import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const {parseIfc4x3Step}=await import(resolve(root,"🚪️io/step.ts"));
const {extractIfc4x3Triangles}=await import(resolve(root,"🚪️io/geometry.ts"));
const snapshot=await parseIfc4x3Step(await readFile(resolve(root,"🧪️fixtures/official/slab-openings.ifc"),"utf8"));
for (const maxWork of [undefined,8_000_000]) {
 const started=performance.now();
 const result=await extractIfc4x3Triangles(snapshot,maxWork===undefined?{}:{booleanEvaluation:{maxWork}});
 console.log(JSON.stringify({maxWork,elapsedMs:performance.now()-started,meshes:result.artifact?.map((mesh:any)=>({id:String(mesh.entityId),product:String(mesh.productId),triangles:mesh.indices.length/3,vertices:mesh.positions.length})),diagnostics:result.diagnostics},(_,value)=>typeof value==="bigint"?value.toString():value));
}

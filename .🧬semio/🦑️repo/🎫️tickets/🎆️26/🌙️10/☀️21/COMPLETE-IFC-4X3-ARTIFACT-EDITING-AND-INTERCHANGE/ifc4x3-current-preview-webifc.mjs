import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
const ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE";
const fixtures="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official";
const {IfcAPI}=createRequire(import.meta.url)(resolve(ticket,"🗑️generated/web-ifc-proof/web-ifc-api-node.js"));
const api=new IfcAPI(); await api.Init();
for(const [file,ids,product] of [["tessellation-with-individual-colors",[201,202,203],null],["column-extruded-solid",[202],210],["grid-placement",[],293]]) {
 const model=api.OpenModel(await readFile(resolve(fixtures,file+".ifc")));
 try { const lines=ids.map(id=>api.GetRawLineData(model,id)); let triangles=null;if(product!==null){const mesh=api.GetFlatMesh(model,product);triangles=[];for(let i=0;i<mesh.geometries.size();i++){const geom=api.GetGeometry(model,mesh.geometries.get(i).geometryExpressID);triangles.push(geom.GetIndexDataSize()/3);geom.delete();}}console.log(JSON.stringify({file,schema:api.GetModelSchema(model),lines,product,triangles})); } finally {api.CloseModel(model);}
}

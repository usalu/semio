/** 🔬 Observe independent geometry for the checked-in compound alignment and section. */
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {resolve} from "node:path";
const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js"));
const api=new web.IfcAPI();
const source=new Uint8Array(await Bun.file(process.argv[2]!).arrayBuffer());
await api.Init();
const model=api.OpenModel(source);
try{
  const cross=api.GetAllCrossSections3D(model),alignment=api.GetAllAlignments(model),mesh=api.GetFlatMesh(model,107);
  const curves=(items:{points?:unknown[]; indices?:number[]}[])=>items.map(curve=>({count:curve.points?.length,first:curve.points?.[0],last:curve.points?.at(-1),keys:Object.keys(curve)}));
  const select=(value:any):any=>Array.isArray(value)?value.map(select):value&&typeof value==="object"?Object.fromEntries(Object.entries(value).map(([key,v])=>[key,key==="curves"&&Array.isArray(v)?curves(v):select(v)])):value;
  const parts=[];
  for(let i=0;i<mesh.geometries.size();i++){
    const part=mesh.geometries.get(i),geometry=api.GetGeometry(model,part.geometryExpressID);
    try{parts.push({id:part.geometryExpressID,vertices:geometry.GetVertexDataSize()/6,triangles:geometry.GetIndexDataSize()/3});}
    finally{geometry.delete();}
  }
  console.log(JSON.stringify({version:"0.0.81",schema:api.GetModelSchema(model),sha256:createHash("sha256").update(source).digest("hex"),cross:select(cross),alignment:select(alignment),mesh:parts}));
}finally{api.CloseModel(model);api.Dispose();}

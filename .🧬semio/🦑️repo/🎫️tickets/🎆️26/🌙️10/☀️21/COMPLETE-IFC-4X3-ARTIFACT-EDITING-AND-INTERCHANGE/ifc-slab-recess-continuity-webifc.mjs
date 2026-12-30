import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";
import { join } from "node:path";
const web=createRequire(import.meta.url)("./🗑️generated/web-ifc-proof/web-ifc-api-node.js"),api=new web.IfcAPI();
await api.Init();
try {for(const [file,count,expected,recessCount] of [["three.ifc",3,2.05,1],["removed.ifc",2,2.15,0],["two-recesses.ifc",3,2.0875,2]]){
  const model=api.OpenModel(await readFile(join(process.env.IFC_CAPTURE_DIR ?? fileURLToPath(new URL("./🗑️generated/", import.meta.url)), "ifc-slab-recess-continuity", file)));
  try {const ids=api.GetLineIDsWithType(model,web.IFCRELVOIDSELEMENT);assert.equal(ids.size(),count);
    const kinds=[];for(let i=0;i<ids.size();i++){const relation=api.GetLine(model,ids.get(i));assert.equal(relation.RelatingBuildingElement.value,21);kinds.push(api.GetLine(model,relation.RelatedOpeningElement.value).PredefinedType.value);}assert.equal(kinds.filter(x=>x==="RECESS").length,recessCount);
    const mesh=api.GetFlatMesh(model,21);assert.equal(mesh.geometries.size(),1);const part=mesh.geometries.get(0),geo=api.GetGeometry(model,part.geometryExpressID);
    try {const vertices=api.GetVertexArray(geo.GetVertexData(),geo.GetVertexDataSize()),indices=api.GetIndexArray(geo.GetIndexData(),geo.GetIndexDataSize()),m=part.flatTransformation;
      const p=i=>{const x=vertices[6*i],y=vertices[6*i+1],z=vertices[6*i+2];return [0,1,2].map(n=>m[n+12]+x*m[n]+y*m[n+4]+z*m[n+8]);};let volume=0;
      for(let i=0;i<indices.length;i+=3){const [a,b,c]=[p(indices[i]),p(indices[i+1]),p(indices[i+2])];volume+=(a[0]*(b[1]*c[2]-b[2]*c[1])+a[1]*(b[2]*c[0]-b[0]*c[2])+a[2]*(b[0]*c[1]-b[1]*c[0]))/6;}
      assert.ok(Math.abs(Math.abs(volume)-expected)<1e-5,`volume ${volume}`);console.log(JSON.stringify({file,relations:count,kinds,volume:Math.abs(volume)}));
    } finally {geo.delete();}
  } finally {api.CloseModel(model);}
}} finally {api.Dispose();}

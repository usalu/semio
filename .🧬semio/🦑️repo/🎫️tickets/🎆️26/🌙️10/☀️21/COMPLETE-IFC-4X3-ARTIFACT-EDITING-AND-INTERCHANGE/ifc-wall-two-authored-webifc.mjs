import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
const web=createRequire(resolve(process.argv[2],"package.json"))("web-ifc"),api=new web.IfcAPI();await api.Init();
const model=api.OpenModel(await readFile(new URL("./🗑️generated/ifc-wall-two-authored.ifc",import.meta.url)));
try {
 const relations=api.GetLineIDsWithType(model,web.IFCRELVOIDSELEMENT),openings=api.GetLineIDsWithType(model,web.IFCOPENINGELEMENT);
 assert.equal(relations.size(),2);assert.equal(openings.size(),2);
 const host=api.GetLine(model,16),ids=new Set();
 for(let i=0;i<relations.size();i++){const relation=api.GetLine(model,relations.get(i));assert.equal(relation.RelatingBuildingElement.value,16);ids.add(relation.RelatedOpeningElement.value);const opening=api.GetLine(model,relation.RelatedOpeningElement.value);assert.equal(api.GetLine(model,opening.ObjectPlacement.value).PlacementRelTo.value,host.ObjectPlacement.value);}
 assert.equal(ids.size,2);
 const mesh=api.GetFlatMesh(model,16);let volume=0,triangles=0;
 for(let j=0;j<mesh.geometries.size();j++){
  const instance=mesh.geometries.get(j),geo=api.GetGeometry(model,instance.geometryExpressID);
  try{
   const vertices=api.GetVertexArray(geo.GetVertexData(),geo.GetVertexDataSize()),indices=api.GetIndexArray(geo.GetIndexData(),geo.GetIndexDataSize()),m=instance.flatTransformation;
   const point=i=>{const x=vertices[6*i],y=vertices[6*i+1],z=vertices[6*i+2];return [0,1,2].map(n=>m[n+12]+x*m[n]+y*m[n+4]+z*m[n+8]);};
   let part=0;for(let i=0;i<indices.length;i+=3){const [a,b,c]=[point(indices[i]),point(indices[i+1]),point(indices[i+2])];part+=(a[0]*(b[1]*c[2]-b[2]*c[1])+a[1]*(b[2]*c[0]-b[0]*c[2])+a[2]*(b[0]*c[1]-b[1]*c[0]))/6;}volume+=Math.abs(part);triangles+=indices.length/3;
  }finally{geo.delete();}
 }
 assert.ok(Math.abs(volume-1.93)<1e-5,"mesh volume "+volume);
 console.log(JSON.stringify({volume,triangles,relations:relations.size()}));
}finally{api.CloseModel(model);api.Dispose();}

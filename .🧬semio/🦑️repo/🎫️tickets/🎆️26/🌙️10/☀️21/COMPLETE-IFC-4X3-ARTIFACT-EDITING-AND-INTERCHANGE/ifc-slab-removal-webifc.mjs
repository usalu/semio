import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
const web=createRequire(import.meta.url)("./🗑️generated/web-ifc-proof/web-ifc-api-node.js"), api=new web.IfcAPI();
await api.Init();
try {
  for (const [removed, opening, relation] of [[36,48,49],[48,36,37]]) {
    const bytes=await readFile(new URL(`./🗑️generated/ifc-slab-removal/removed-${removed}.ifc`,import.meta.url));
    const model=api.OpenModel(bytes);
    try {
      assert.equal(api.GetLine(model,21).constructor.name,"IfcSlab");
      assert.equal(api.GetLine(model,opening).constructor.name,"IfcOpeningElement");
      const rel=api.GetLine(model,relation);
      assert.equal(rel.RelatingBuildingElement.value,21);
      assert.equal(rel.RelatedOpeningElement.value,opening);
      const mesh=api.GetFlatMesh(model,21);
      assert.equal(mesh.geometries.size(),1);
      const part=mesh.geometries.get(0), geo=api.GetGeometry(model,part.geometryExpressID);
      try {
        const vertices=api.GetVertexArray(geo.GetVertexData(),geo.GetVertexDataSize()), indices=api.GetIndexArray(geo.GetIndexData(),geo.GetIndexDataSize()), m=part.flatTransformation;
        const point=i=>{const x=vertices[6*i],y=vertices[6*i+1],z=vertices[6*i+2];return [0,1,2].map(n=>m[n+12]+x*m[n]+y*m[n+4]+z*m[n+8]);};
        let volume=0;
        for(let i=0;i<indices.length;i+=3){const [a,b,c]=[point(indices[i]),point(indices[i+1]),point(indices[i+2])];volume+=(a[0]*(b[1]*c[2]-b[2]*c[1])+a[1]*(b[2]*c[0]-b[0]*c[2])+a[2]*(b[0]*c[1]-b[1]*c[0]))/6;}
        assert.ok(Math.abs(Math.abs(volume)-2.2)<1e-5,`volume ${volume}`);
        console.log(JSON.stringify({removed,opening,relation,volume:Math.abs(volume)}));
      } finally {geo.delete();}
    } finally {api.CloseModel(model);}
  }
} finally {api.Dispose();}

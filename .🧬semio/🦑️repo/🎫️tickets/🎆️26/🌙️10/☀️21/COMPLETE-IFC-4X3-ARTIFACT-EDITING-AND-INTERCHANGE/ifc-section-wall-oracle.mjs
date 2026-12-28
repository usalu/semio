import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {resolve} from "node:path";
const ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE";
const {IfcAPI}=createRequire(import.meta.url)(resolve(ticket,"🗑️generated/web-ifc-proof/web-ifc-api-node.js"));
const api=new IfcAPI();await api.Init();const bytes=await readFile(resolve(process.env.IFC_POC_TEST_DIR,"wall.ifc")),model=api.OpenModel(bytes);
try {const mesh=api.GetFlatMesh(model,16);assert.equal(mesh.geometries.size(),1);const placed=mesh.geometries.get(0),mat=placed.flatTransformation,g=api.GetGeometry(model,placed.geometryExpressID);try{const data=api.GetVertexArray(g.GetVertexData(),g.GetVertexDataSize()),indices=api.GetIndexArray(g.GetIndexData(),g.GetIndexDataSize()),low=[Infinity,Infinity,Infinity],high=[-Infinity,-Infinity,-Infinity];for(let i=0;i<data.length;i+=6)for(let k=0;k<3;k++){const x=mat[k]*data[i]+mat[4+k]*data[i+1]+mat[8+k]*data[i+2]+mat[12+k];low[k]=Math.min(low[k],x);high[k]=Math.max(high[k],x);}assert.equal(indices.length/3,12);for(let i=0;i<3;i++){assert.ok(Math.abs(low[i]-[-2,0,-.1][i])<1e-6);assert.ok(Math.abs(high[i]-[2,3,.1][i])<1e-6);}console.log(JSON.stringify({product:16,triangles:indices.length/3,worldLow:low,worldHigh:high,sectionAxis:0,midpoint:0}));}finally{g.delete();}}finally{api.CloseModel(model);}

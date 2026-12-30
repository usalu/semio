/** 📐 Independently measures authored wall dimensions before and after. */
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {join} from "node:path";
const capture=process.env.IFC_CAPTURE_DIR??new URL("./🗑️generated/",import.meta.url),file=name=>typeof capture==="string"?join(capture,name):new URL(name,capture),web=createRequire(import.meta.url)("./🗑️generated/web-ifc-proof/web-ifc-api-node.js"),api=new web.IfcAPI();
await api.Init();const before=api.OpenModel(await readFile(process.env.IFC_WALL_DIMENSIONS_BEFORE??file("ifc-wall-dimensions-before.ifc"))),after=api.OpenModel(await readFile(process.env.IFC_WALL_DIMENSIONS_OUTPUT??file("ifc-wall-dimensions-after.ifc")));
try{
 const measure=model=>{const mesh=api.GetFlatMesh(model,21);assert.equal(mesh.geometries.size(),1);const part=mesh.geometries.get(0),geo=api.GetGeometry(model,part.geometryExpressID);try{const v=api.GetVertexArray(geo.GetVertexData(),geo.GetVertexDataSize()),indices=api.GetIndexArray(geo.GetIndexData(),geo.GetIndexDataSize()),m=part.flatTransformation;const point=i=>{const x=v[6*i],y=v[6*i+1],z=v[6*i+2],p=[0,1,2].map(n=>m[n+12]+x*m[n]+y*m[n+4]+z*m[n+8]);return [p[0],-p[2],p[1]]};let volume=0,min=[Infinity,Infinity,Infinity],max=[-Infinity,-Infinity,-Infinity];for(let i=0;i<indices.length;i+=3){const [a,b,c]=[point(indices[i]),point(indices[i+1]),point(indices[i+2])];for(const p of [a,b,c])for(let n=0;n<3;n++){min[n]=Math.min(min[n],p[n]);max[n]=Math.max(max[n],p[n]);}volume+=(a[0]*(b[1]*c[2]-b[2]*c[1])+a[1]*(b[2]*c[0]-b[0]*c[2])+a[2]*(b[0]*c[1]-b[1]*c[0]))/6;}return {volume:Math.abs(volume),min,max};}finally{geo.delete();}};
 const a=measure(before),b=measure(after);for(const [v,x] of [[a.volume,2.4],[b.volume,6],[b.min[0],-2.5],[b.max[0],2.5],[b.min[1],-.15],[b.max[1],.15],[b.min[2],0],[b.max[2],4]])assert.ok(Math.abs(v-x)<1e-5,JSON.stringify({a,b,v,x}));const old=api.GetLine(before,21),next=api.GetLine(after,21);assert.deepEqual(old,next);console.log(JSON.stringify({before:a,after:b}));
}finally{api.CloseModel(before);api.CloseModel(after);api.Dispose();}

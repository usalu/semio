/** 🔍 Independently inspects scoped IFC exports through the pinned WebIFC interface. */
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {pathToFileURL} from "node:url";
import {resolve} from "node:path";
const web=createRequire(import.meta.url)("./🗑️generated/web-ifc-proof/web-ifc-api-node.js");
const compare=(a,b)=>{for(let i=0;i<a.length;i++){if(a[i]!==b[i])return a[i]-b[i];}return 0;};
function inspect(api,model,spec,expectedName){
 assert.equal(api.GetModelSchema(model),"IFC4X3_ADD2");
 const ids=api.GetAllLines(model),matches=[];
 try{for(let i=0;i<ids.size();i++){const line=api.GetLine(model,ids.get(i));if(line&&Object.hasOwn(line,"GlobalId")&&line.GlobalId?.value===spec.globalId)matches.push(line);}}finally{ids.delete?.();}
 assert.equal(matches.length,1,"target GlobalId must identify exactly one typed IFC root");
 const root=matches[0];assert.equal(api.GetNameFromTypeCode(root.type).toUpperCase(),spec.type,"target type mismatch");assert.equal(root.Name?.value,expectedName,"target Name mismatch");
 const mesh=api.GetFlatMesh(model,root.expressID),triangles=[];let parts=0,volume=0,min=[Infinity,Infinity,Infinity],max=[-Infinity,-Infinity,-Infinity];
 try{parts=mesh.geometries.size();assert.ok(parts>0&&parts<=256,"bounded nonempty geometry required");
 for(let g=0;g<parts;g++){const part=mesh.geometries.get(g),geo=api.GetGeometry(model,part.geometryExpressID);try{
 const vertices=api.GetVertexArray(geo.GetVertexData(),geo.GetVertexDataSize()),indices=api.GetIndexArray(geo.GetIndexData(),geo.GetIndexDataSize()),m=part.flatTransformation;
 assert.ok(indices.length>0&&indices.length%3===0&&triangles.length+indices.length/3<=200000);
 const point=i=>{assert.ok(Number.isInteger(i)&&i>=0&&6*i+2<vertices.length);const x=vertices[6*i],y=vertices[6*i+1],z=vertices[6*i+2],p=[0,1,2].map(n=>m[n+12]+x*m[n]+y*m[n+4]+z*m[n+8]);assert.ok(p.every(Number.isFinite));return p;};
 for(let i=0;i<indices.length;i+=3){const [a,b,c]=[point(indices[i]),point(indices[i+1]),point(indices[i+2])];for(const p of [a,b,c])for(let n=0;n<3;n++){min[n]=Math.min(min[n],p[n]);max[n]=Math.max(max[n],p[n]);}volume+=(a[0]*(b[1]*c[2]-b[2]*c[1])+a[1]*(b[2]*c[0]-b[0]*c[2])+a[2]*(b[0]*c[1]-b[1]*c[0]))/6;triangles.push([a,b,c].sort(compare).flat());}
 }finally{geo.delete();}}
 }finally{mesh.delete?.();}
 triangles.sort(compare);assert.ok(min.every(Number.isFinite)&&max.every(Number.isFinite)&&Number.isFinite(volume));return {id:root.expressID,type:spec.type,name:expectedName,parts,triangles,min,max,volume:Math.abs(volume)};
}
function equalGeometry(a,b,t){const near=(x,y)=>Math.abs(x-y)<=t.absolute+t.relative*Math.max(Math.abs(x),Math.abs(y));assert.equal(a.parts,b.parts);assert.equal(a.triangles.length,b.triangles.length);for(const key of ["min","max"])for(let i=0;i<3;i++)assert.ok(near(a[key][i],b[key][i]),key);assert.ok(near(a.volume,b.volume),"volume");for(let i=0;i<a.triangles.length;i++)for(let j=0;j<9;j++)assert.ok(near(a.triangles[i][j],b.triangles[i][j]),"triangle geometry");}
/** 🧬 Compares two editor exports and a separate foreign artifact control. */
export async function inspectIfcReconnectExports(files,spec){
 assert.ok(spec&&/^[0-3][0-9A-Za-z_$]{21}$/.test(spec.globalId)&&typeof spec.type==="string"&&spec.names&&spec.tolerances);
 const t=spec.tolerances;assert.ok(Number.isFinite(t.absolute)&&t.absolute>0&&Number.isFinite(t.relative)&&t.relative>=0);
 const api=new web.IfcAPI();await api.Init();const models=[];
 try{const result={};for(const [key,name] of [["baseline",spec.names.baseline],["competing",spec.names.competing],["converged",spec.names.converged],["foreignBefore",spec.names.foreign],["foreignAfter",spec.names.foreign]]){assert.equal(typeof name,"string");assert.ok(typeof files[key]==="string"&&files[key]);const model=api.OpenModel(await readFile(files[key]));models.push(model);result[key]=inspect(api,model,spec,name);}equalGeometry(result.baseline,result.competing,t);equalGeometry(result.baseline,result.converged,t);equalGeometry(result.foreignBefore,result.foreignAfter,t);return Object.fromEntries(Object.entries(result).map(([k,v])=>[k,{id:v.id,type:v.type,name:v.name,parts:v.parts,triangles:v.triangles.length,min:v.min,max:v.max,volume:v.volume}]));}
 finally{for(const model of models)api.CloseModel(model);api.Dispose();}
}
if(process.argv[1]&&import.meta.url===pathToFileURL(resolve(process.argv[1])).href){assert.ok(process.argv[2],"provide JSON spec with files");const spec=JSON.parse(await readFile(process.argv[2],"utf8"));console.log(JSON.stringify(await inspectIfcReconnectExports(spec.files,spec)));}

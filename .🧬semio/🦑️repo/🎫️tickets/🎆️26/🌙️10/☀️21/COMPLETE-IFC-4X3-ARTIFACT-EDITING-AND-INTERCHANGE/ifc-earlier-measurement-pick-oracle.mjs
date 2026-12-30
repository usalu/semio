import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join,resolve } from "node:path";

const [fixture,idText,widthText,heightText]=process.argv.slice(2);
const id=Number(idText),width=Number(widthText),height=Number(heightText);
assert.ok(fixture&&Number.isSafeInteger(id)&&id>0&&width>0&&height>0);
const require=createRequire(import.meta.url);
const {IfcAPI}=require(join(import.meta.dirname,"🗑️generated","web-ifc-proof","web-ifc-api-node.js"));
const api=new IfcAPI();
await api.Init();
const model=api.OpenModel(await readFile(resolve(fixture)));
const faces=[];
try {
 const placed=api.GetFlatMesh(model,id).geometries;
 assert.ok(placed.size()>0);
 for(let index=0;index<placed.size();index++){
  const item=placed.get(index);
  const matrix=item.flatTransformation;
  const geometry=api.GetGeometry(model,item.geometryExpressID);
  try{
   const flat=api.GetVertexArray(geometry.GetVertexData(),geometry.GetVertexDataSize());
   const topology=api.GetIndexArray(geometry.GetIndexData(),geometry.GetIndexDataSize());
   const points=[];
   for(let i=0;i<flat.length;i+=6){
    const x=flat[i],y=flat[i+1],z=flat[i+2];
    const world=[matrix[0]*x+matrix[4]*y+matrix[8]*z+matrix[12],
     matrix[1]*x+matrix[5]*y+matrix[9]*z+matrix[13],
     matrix[2]*x+matrix[6]*y+matrix[10]*z+matrix[14]];
    points.push([world[0],-world[2],world[1]]);
   }
   for(let i=0;i<topology.length;i+=3)faces.push([points[topology[i]],points[topology[i+1]],points[topology[i+2]]]);
  } finally {geometry.delete();}
 }
} finally {api.CloseModel(model);}
const cross=(a,b,c)=>(b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]);
const candidates=faces.map(vertices=>({vertices,area:cross(...vertices)})).filter(row=>Math.abs(row.area)>1e-8);
const sample=(vertices,weights)=>[0,1,2].map(axis=>vertices.reduce((sum,p,i)=>sum+p[axis]*weights[i],0));
function topAt(point){
 let top=-Infinity;
 for(const {vertices:[a,b,c],area} of candidates){
  const u=cross(b,c,point)/area,v=cross(c,a,point)/area,w=cross(a,b,point)/area;
  if(u>=-1e-8&&v>=-1e-8&&w>=-1e-8)top=Math.max(top,u*a[2]+v*b[2]+w*c[2]);
 }
 return top;
}
const weightPairs=[[[0.6,0.2,0.2],[0.2,0.6,0.2]],[[0.6,0.2,0.2],[0.2,0.2,0.6]]];
let chosen;
for(const {vertices} of [...candidates].sort((a,b)=>Math.abs(b.area)-Math.abs(a.area))){
 for(const pair of weightPairs){
  const [a,b]=pair.map(w=>sample(vertices,w));
  if(Math.abs(topAt(a)-a[2])>1e-5||Math.abs(topAt(b)-b[2])>1e-5)continue;
  const distance=Math.hypot(...a.map((v,i)=>v-b[i]));
  if(!chosen||distance>chosen.distance)chosen={a,b,distance};
 }
}
assert.ok(chosen);
const min=[Infinity,Infinity],max=[-Infinity,-Infinity];
for(const vertices of faces)for(const point of vertices)for(let axis=0;axis<2;axis++){
 min[axis]=Math.min(min[axis],point[axis]);max[axis]=Math.max(max[axis],point[axis]);
}
const centre=[(max[0]+min[0])/2,(max[1]+min[1])/2];
const pixelsPerMetre=Math.min(width*0.8/(max[0]-min[0]),height*0.8/(max[1]-min[1]));
assert.ok(Number.isFinite(pixelsPerMetre)&&pixelsPerMetre>0);
const positions=[chosen.a,chosen.b].map(p=>[width/2+(p[0]-centre[0])*pixelsPerMetre,height/2+(p[1]-centre[1])*pixelsPerMetre]);
assert.ok(positions.every(([x,y])=>x>8&&x<width-8&&y>8&&y<height-8));
console.log(JSON.stringify({id,positions,distance:chosen.distance,points:[chosen.a,chosen.b],bounds:{min,max},pixelsPerMetre,pixelToleranceMetres:2/pixelsPerMetre}));

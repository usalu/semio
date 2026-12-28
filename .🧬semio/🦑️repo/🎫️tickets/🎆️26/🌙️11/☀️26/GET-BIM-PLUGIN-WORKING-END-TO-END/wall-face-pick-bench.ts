import {Ray,Vector3} from "three";
import {raycastSurfaces} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/📐️working-plane/🧱️surface/🟦️.ts";
const count=100000,positions:number[]=[],indices:number[]=[];
for(let i=0;i<count;i++){const x=(i%100)*0.1,y=Math.floor(i/100)*0.01;positions.push(x,y,0,x+0.1,y,0,x,y+0.01,0);indices.push(3*i,3*i+1,3*i+2);}
const meshes=[{id:"wall",data:{positions,indices,normals:[]}}],instances=[{id:"wall"}],ray=new Ray(new Vector3(1,1,1),new Vector3(0,0,-1));
const times:number[]=[];for(let i=0;i<6;i++){const start=performance.now();const hit=raycastSurfaces(ray,instances,meshes,null);const elapsed=performance.now()-start;if(!hit)throw Error("Expected hit");if(i)times.push(elapsed);}
console.log(JSON.stringify({triangles:count,samplesMs:times}));

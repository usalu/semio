/** ⚖️ Independent Three.js OBJ/STL volume oracle for the small centered stock law. */
import assert from "node:assert/strict";
import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";
import { STLLoader } from "three/examples/jsm/loaders/STLLoader.js";
import { Vector3 } from "three";
const triangles=[[1,3,2],[1,4,3],[5,6,7],[5,7,8],[1,2,6],[1,6,5],[2,3,7],[2,7,6],[3,4,8],[3,8,7],[4,1,5],[4,5,8]];
const corners=[[0,0,0],[1,0,0],[1,1,0],[0,1,0],[0,0,1],[1,0,1],[1,1,1],[0,1,1]];
function volume(geometry){
 const p=geometry.getAttribute("position"),a=new Vector3(),b=new Vector3(),c=new Vector3(),cross=new Vector3();let sum=0;
 for(let i=0;i<p.count;i+=3){a.fromBufferAttribute(p,i);b.fromBufferAttribute(p,i+1);c.fromBufferAttribute(p,i+2);sum+=a.dot(cross.crossVectors(b,c))/6;}
 return Math.abs(sum);
}
for(const dimensions of [[0.045,0.045,0.045],[0.3,0.2,0.1]]){
 const points=corners.map(point=>point.map((x,i)=>(x-.5)*dimensions[i]));
 const obj=points.map(point=>`v ${point.join(" ")}\n`).join("")+triangles.map(face=>`f ${face.join(" ")}\n`).join("");
 const stl=new ArrayBuffer(84+50*triangles.length),view=new DataView(stl);view.setUint32(80,triangles.length,true);
 triangles.forEach((face,i)=>{let o=84+i*50+12;for(const vertex of face)for(const coordinate of points[vertex-1]){view.setFloat32(o,coordinate,true);o+=4;}});
 const q=dimensions.map(d=>2*Math.fround(d/2)),expected=q.reduce((a,b)=>a*b,1), ideal=dimensions.reduce((a,b)=>a*b,1);
 for(const [name,geometry] of [["OBJ",new OBJLoader().parse(obj).children[0].geometry],["STL",new STLLoader().parse(stl)]]){
  const actual=volume(geometry);assert.ok(Math.abs(actual-expected)<expected*1e-12,`${name} ${dimensions} ${actual} != ${expected}`);
  if(dimensions[0]===0.3)assert.ok(Math.abs(actual-ideal)>1e-10,`${name}: original absolute tolerance unexpectedly passes`);
 }
 const remaining=(q[0]/2+dimensions[0]/2-0.025)*q[1]*q[2];assert.ok(remaining>0&&remaining<expected);
}
console.log("Three.js independently confirms f32 OBJ/STL stock volumes and strict positive cut bounds");

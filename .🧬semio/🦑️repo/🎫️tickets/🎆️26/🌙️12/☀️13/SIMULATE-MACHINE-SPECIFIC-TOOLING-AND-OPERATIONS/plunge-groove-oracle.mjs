import assert from "node:assert/strict";
import {Shape,ShapeGeometry,Vector2,Vector3} from "three";
const f=await Bun.file(import.meta.dir+"/plunge-groove-contract.json").json();
const [min,max]=f.stock, {radius,kerf,depth,minWeb,travel}=f.tool;
const cut=depth-radius;
const samples=32768, cap=[];
for(let i=0;i<samples;i++){
 const a=2*Math.PI*i/samples, b=2*Math.PI*(i+1)/samples;
 const p=new Vector2(radius*Math.cos(a),radius*Math.sin(a));
 const q=new Vector2(radius*Math.cos(b),radius*Math.sin(b));
 if(p.y<=cut)cap.push(p);
 if((p.y-cut)*(q.y-cut)<0)cap.push(p.lerp(q,(cut-p.y)/(q.y-p.y)));
}
const halfWidth=Math.max(...cap.map(p=>Math.abs(p.x)));
const mesh=new ShapeGeometry(new Shape(cap));
const vertices=mesh.getAttribute("position"), indices=mesh.getIndex();
let area=0;
for(let i=0;i<indices.count;i+=3){
 const a=new Vector3().fromBufferAttribute(vertices,indices.getX(i));
 const b=new Vector3().fromBufferAttribute(vertices,indices.getX(i+1));
 const c=new Vector3().fromBufferAttribute(vertices,indices.getX(i+2));
 area+=b.sub(a).cross(c.sub(a)).length()*0.5;
}
const accepted=[];
for(const row of f.tests){
 const [a,b]=[row.start,row.end].map(p=>new Vector2(p[0],p[1]));
 const axis=b.clone().sub(a), length=axis.length();
 if(!row.timber||length<=1e-8||length>travel||row.start[2]!==max[2]||row.end[2]!==max[2]||max[2]-min[2]<depth+minWeb)continue;
 axis.normalize();
 const side=new Vector2(-axis.y,axis.x).multiplyScalar(kerf/2);
 const left=a.clone().addScaledVector(axis,-halfWidth),right=b.clone().addScaledVector(axis,halfWidth);
 const fits=[left,right].flatMap(p=>[p.clone().add(side),p.clone().sub(side)]).every(p=>p.x>min[0]&&p.x<max[0]&&p.y>min[1]&&p.y<max[1]);
 if(!fits)continue;
 accepted.push(row.id);
 assert(Math.abs((area+length*depth)*kerf-f.expected.removedVolume)<1e-10);
}
assert.deepEqual(accepted,f.expected.fits);
assert(Math.abs(halfWidth-f.expected.chord)<1e-7);
console.log("Three.js confirms both curved ends, the blind volume and the contained feed");

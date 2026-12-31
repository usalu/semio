import { generateTransverseBelt } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🔪️solid-cut/🌐️sphere-cut/transverse-belt.ts";
import { Vector3 } from "three";
const stock={center:new Vector3(0,0,0),radius:1}, cutters=[{center:new Vector3(.2,.6,0),radius:.8},{center:new Vector3(.2,-.6,0),radius:.8}], n=16, angle=Math.PI/8;
function cap(first,second,outside=false) {
 const d=second.center.clone().sub(first.center), distance=d.length(), toward=d.divideScalar(distance), axial=(distance*distance+first.radius**2-second.radius**2)/(2*distance), center=first.center.clone().addScaledVector(toward,axial), axis=toward.clone().multiplyScalar(outside?-1:1), seed=Math.abs(axis.x)<.8?new Vector3(1,0,0):new Vector3(0,1,0),u=new Vector3().crossVectors(axis,seed).normalize(),v=new Vector3().crossVectors(axis,u),radius=Math.sqrt(first.radius**2-axial**2);
 const points=Array.from({length:n},(_,i)=>center.clone().addScaledVector(u,radius*Math.cos(2*Math.PI*i/n)).addScaledVector(v,radius*Math.sin(2*Math.PI*i/n)).toArray());
 return {center:center.toArray(),axis:axis.toArray(),u:u.toArray(),v:v.toArray(),radius,points};
}
function run(s,caps) {let g=generateTransverseBelt({center:s.center.toArray(),radius:s.radius},caps,{maxAngle:angle,maxChecks:2000000}),step=g.next();while(!step.done)step=g.next();return step.value;}
const rims=cutters.map(cutter=>cap(stock,cutter)), seam=cap(cutters[0],cutters[1]);
const reverse={...seam,axis:seam.axis.map(v=>-v),v:seam.v.map(v=>-v),points:seam.points.map((_,i)=>seam.points[(n-i)%n])};
const s=run(stock,rims), a=run(cutters[0],[rims[0],seam]), b=run(cutters[1],[rims[1],reverse]);
const point=(mesh,i)=>new Vector3(mesh.positions[3*i],mesh.positions[3*i+1],mesh.positions[3*i+2]);
let outside=0, max=0;
for(let i=0;i<s.indices.length;i+=3){const p=point(s,s.indices[i]),q=point(s,s.indices[i+1]),r=point(s,s.indices[i+2]),normal=q.sub(p).cross(r.sub(p)).normalize(); for(const mesh of [a,b]) for(let j=0;j<mesh.positions.length/3;j++){const h=normal.dot(point(mesh,j).sub(p));if(h>1e-8){outside++;max=Math.max(max,h);}}}
console.log(JSON.stringify({stockVertices:s.positions.length/3,firstVertices:a.positions.length/3,secondVertices:b.positions.length/3,checks:[s.checks,a.checks,b.checks],stockOutside:outside,maxPenetration:max}));

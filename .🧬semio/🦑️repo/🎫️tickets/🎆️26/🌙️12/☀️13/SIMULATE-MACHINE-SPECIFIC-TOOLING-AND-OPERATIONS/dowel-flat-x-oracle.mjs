import assert from "node:assert/strict";
import {Vector3,Matrix4} from "three";
const f=await Bun.file(import.meta.dir+"/wood-dowel-jig-mating.json").json();
const map=new Matrix4().makeRotationAxis(new Vector3(1,1,1).normalize(),2*Math.PI/3);
for(const [index,fromMax] of [[0,true],[1,false]]){
 const bounds=f.members[index].bounds, origin=new Vector3(...bounds[0]), size=new Vector3(...bounds[1]).sub(origin);
 const datum=new Vector3(...(index===0?f.datumA:f.datumB));
 const local=new Vector3(datum.y-origin.y,datum.z-origin.z,fromMax?size.x:0);
 assert(local.clone().applyMatrix4(map).add(origin).distanceTo(datum)<1e-12);
 const inward=new Vector3(0,0,fromMax?-1:1).applyMatrix4(map);
 assert(inward.distanceTo(new Vector3(fromMax?-1:1,0,0))<1e-12);
 const depth=f.machine.socketDepth,embed=f.dowel.length/2,web=size.x-depth;
 assert(depth>embed);assert(web>=f.machine.minimumWeb);
 assert(Math.abs(Math.PI*f.machine.socketRadius**2*depth-f.expected.socketVolume)<1e-18);
}
console.log("Three.js cyclic transform, opposing bore axes, both retained webs and embeds agree.");

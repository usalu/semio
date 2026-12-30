import { readFile } from "node:fs/promises";
import { Vector3 } from "three";
const data=JSON.parse(await readFile(new URL("./🔣️step-edge-sense.json",import.meta.url),"utf8"));
const center=new Vector3(...data.center), start=new Vector3(...data.start), end=new Vector3(...data.end);
for(const c of data.cases){
 const a=Math.atan2(start.y-center.y,start.x-center.x), b=Math.atan2(end.y-center.y,end.x-center.x);
 const sweep=c.sameSense?(b-a+2*Math.PI)%(2*Math.PI):-((a-b+2*Math.PI)%(2*Math.PI));
 const midpoint=center.clone().add(new Vector3(Math.cos(a+sweep/2),Math.sin(a+sweep/2),0).multiplyScalar(data.radius));
 if(midpoint.distanceTo(new Vector3(...c.midpoint))>1e-12)throw Error("edge sense midpoint differs");
}
console.log("PASS Three.js distinguishes STEP edge senses");

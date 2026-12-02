/** 🧳 Measure the rigid tread silhouette against the physical wheel axle. */
import {readFileSync} from "node:fs";
import {resolve,join} from "node:path";
import {Quaternion,Vector3} from "three";
const root=resolve("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/traveller-with-rolling-suitcase"),read=p=>JSON.parse(readFileSync(p,"utf8")),{asset}=read(join(root,"🔣️.json")),radius=asset.rig.bones.find(b=>b.id==="case-wheels").lengthM;
function radiusOf(s){if(s.kind==="revolve")return Math.max(...s.profile.map(p=>p[1]));if(s.kind==="ellipse")return Math.max(s.rx,s.ry);
 if(s.kind==="poly")return Math.max(...s.points.map(p=>Math.hypot(...p)));if(s.kind==="path")return Number(s.d.match(/A ([\d.]+)/u)[1]);
 const q=new Quaternion(...(s.transform?.rotation??[0,0,0,1])).normalize(),tr=new Vector3(...(s.transform?.translation??[0,0,0]));let max=0;
 for(const section of s.sections){const local=new Quaternion(...(section.rotation??[0,0,0,1])).normalize();for(let j=0;j<64;j++){const a=j*Math.PI/32,p=new Vector3(section.rx*Math.cos(a),section.ry*Math.sin(a),0).applyQuaternion(local).add(new Vector3(...section.at)).applyQuaternion(q).add(tr);max=Math.max(max,Math.hypot(p.x,p.y));}}return max;}
let worst=0,probes=0;for(const style of ["realistic","aquarell","manga","retro","goofy","futuristic"]){const data=style==="realistic"?asset:read(join(root,"🎭️styles",style,"🔣️.json")).rendition;let error=0;for(const n of ["50","100","200","500"]){for(const parts of [data.volumes[n].body,...Object.values(data.representations[n].geometry)]){const wheels=parts.filter(s=>s.bone==="case-wheels"&&!s.id.includes("hub"));if(!wheels.length)throw Error(style+" "+n);for(const shape of wheels){error=Math.max(error,Math.abs(radiusOf(shape)-radius));probes++;}}}worst=Math.max(worst,error);console.log(style,error);}
console.log({probes,worst});if(worst>.000002)process.exitCode=1;

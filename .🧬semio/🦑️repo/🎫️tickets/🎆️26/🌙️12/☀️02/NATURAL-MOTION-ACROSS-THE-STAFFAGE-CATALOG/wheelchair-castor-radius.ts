/** 🛞 Calibrate the nine-turn castor to the exact distance of two turns of the large rear tyre. */
import {join,readFileSync,writeFileSync} from "./animal-rig";import {humans} from "./static-work-support";
const file=join(humans,"wheelchair-user","🔣️.json"),raw=readFileSync(file,"utf8"),doc=JSON.parse(raw),a=doc.asset,bone=a.rig.bones.find(b=>b.id==="castor"),r=.305*2/9;
bone.y=r-.305;bone.lengthM=r;
for(const volume of Object.values(a.volumes))for(const s of volume.body.filter(s=>s.bone==="castor"&&s.kind==="revolve"))for(const p of s.profile)if(p[1]===.0678)p[1]=r;
for(const rep of Object.values(a.representations))for(const list of Object.values(rep.geometry))for(const s of list.filter(s=>s.bone==="castor"&&s.kind==="poly"))for(const p of s.points)for(let k=0;k<p.length;k++)if(Math.abs(p[k])===.0678)p[k]=Math.sign(p[k])*r;
if(process.argv.includes("--apply")){if(raw!==readFileSync(file,"utf8"))throw Error("Changed");writeFileSync(file,JSON.stringify(doc,null,2)+(raw.endsWith("\n")?"\n":""));}

/** 🐕 Measure realistic 1:50 volume skin against the ground, including the belly and unplanted limbs. */
import {out,join,readFileSync,native,solveChain,dir} from "./animal-rig";import {cases} from "./animal-transfer-probe";
import {solidOf} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🟦️.ts";
import {tessellateSolid} from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";import {evaluateDrawing} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
for(const [slug,id] of cases){
 const a=JSON.parse(readFileSync(join(dir,slug,"🔣️.json"),"utf8")).asset,c=a.clips.find(k=>k.id===id);
 if(process.argv.includes('--candidate')&&slug==='dairy-cow')a.anchors=JSON.parse(readFileSync(join(out,'cow-skin-anchors.json'),'utf8'));if(process.argv.includes("--candidate"))a.clips[a.clips.indexOf(c)]=JSON.parse(readFileSync(join(out,slug+"-skin.json"),"utf8"));
 const meshes=a.volumes["50"].body.filter(s=>!s.texture).map(s=>{const mesh=tessellateSolid(solidOf(s,s.material),{chordM:.0007,minSegments:12,maxSegments:48});return {id:s.id,bone:s.bone,xyz:mesh.positions}});
 const lowest={};
 for(let i=0;i<=Math.ceil(c.durationS*24);i++){const timeS=Math.min(i/24,c.durationS),q=evaluateDrawing(a,{kind:"clip",clip:id,timeS});for(const {id,bone,xyz} of meshes){const {o,u,v,w}=q.bones[bone].frame;let min=Infinity;for(let i=0;i<xyz.length;i+=3)min=Math.min(min,o.y+xyz[i]*u.y+xyz[i+1]*v.y-xyz[i+2]*w.y);if(!lowest[id]||min<lowest[id][0])lowest[id]=[min,timeS];}}
 console.log(slug,Object.entries(lowest).sort((l,r)=>l[1][0]-r[1][0]).slice(0,12).map(([k,[y,t]])=>[k,+(y*1000).toFixed(2),+t.toFixed(3)]));
}
import {readFileSync,writeFileSync,existsSync} from "node:fs";
import {resolve} from "node:path";
import {Matrix4,Vector3} from "three";
import {solveChain} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import {sampleClip} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
import { evaluateDrawing } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
const path=resolve("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/volleyball-player/🔣️.json"),{asset}=JSON.parse(readFileSync(path,"utf8"));const speeds={walk:[1.4,0],backpedal:[-2,0],jog:[3,0],run:[5.5,0],"shuffle-left":[0,1.5],"shuffle-right":[0,-1.5],"crossover-left":[0,2.6],"crossover-right":[0,-2.6],"swing-block-close":[0,2.6]};
const fixture=resolve(import.meta.dir,"indoor-action-events.json"),actual={};let largest=0,count=0;
for(const c of asset.clips.slice(9)){if(c.id==="pancake")continue;
for(const e of c.events.filter(e=>e.kind==="contact-on"||e.target==="ball-knuckles-r")){if(!e.target||!/(hand|platform|knuckles|ball-centre)/u.test(e.target)||e.target.startsWith("hand-floor"))continue;const a=asset.anchors.find(a=>a.id===(e.target==="swing-block-ball-centre"?"grip-r":e.target));if(!a)throw Error(e.target);const q=sampleClip(asset,c,e.t),f=solveChain(asset.rig,q.offsets,q.root),s=f[a.bone].frame,hip=f.pelvis.frame,world=[0,1,2].map(j=>s.o[j]+s.u[j]*a.x+s.v[j]*a.y+s.w[j]*(a.z??0)-hip.o[j]),local=[hip.u,hip.v,hip.w].map(axis=>axis.reduce((sum,n,j)=>sum+n*world[j],0));actual[c.id+"@"+e.t+"@"+e.target]=local;count++;}}
const expected=JSON.parse(readFileSync(fixture,"utf8"));if(JSON.stringify(Object.keys(expected))!==JSON.stringify(Object.keys(actual)))throw Error("Ball contact event times or anchors changed");for(const [id,p] of Object.entries(actual))largest=Math.max(largest,Math.hypot(...p.map((v,i)=>v-expected[id][i])));console.log({count,largest});if(largest>.003)process.exitCode=1;
const pancake=asset.clips.find(c=>c.id==="pancake"),slide=pancake.contacts.find(s=>s.anchor==="pancake-palm-r");
function point(t,id){const a=asset.anchors.find(a=>a.id===id),q=sampleClip(asset,pancake,t),f=solveChain(asset.rig,q.offsets,q.root)[a.bone].frame;return new Vector3(...[0,1,2].map(j=>f.o[j]+f.u[j]*a.x+f.v[j]*a.y+f.w[j]*(a.z??0)));}
const event=pancake.events.find(e=>e.kind==="contact-on"&&e.target==="ball-dorsum-r"),ball=point(event.t,event.target).y,travel=point(slide.fromS,slide.anchor).distanceTo(point(slide.toS,slide.anchor));let palmError=0,heelDepth=0;
for(let i=0;i<=120;i++){const t=slide.fromS+(slide.toS-slide.fromS)*i/120;palmError=Math.max(palmError,Math.abs(point(t,slide.anchor).y));heelDepth=Math.max(heelDepth,-point(t,"hand-floor-r").y);}
console.log({ball,travel,palmError,heelDepth});if(event.t!==.9||ball<.125||ball>.150||travel<.05||travel>.09||palmError>.003||heelDepth>.002)process.exitCode=1;

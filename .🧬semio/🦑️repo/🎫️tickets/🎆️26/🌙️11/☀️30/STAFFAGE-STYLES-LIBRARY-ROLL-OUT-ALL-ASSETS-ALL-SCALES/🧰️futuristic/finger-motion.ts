/** 🖐️ Exercise one supported proximal joint and measure its own tip and the opposite hand. */
import {readFileSync} from "node:fs";
import {evaluate} from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
for(const [slug,scales] of [["leaning-person",[50]],["elderly-with-cane",[50,100,200]]] as const){
 const directory="🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/"+slug+"/";
 const asset=JSON.parse(readFileSync(directory+"🔣️.json","utf8")).asset;
 asset.representations=JSON.parse(readFileSync(directory+"🎭️styles/futuristic/🔣️.json","utf8")).rendition.representations;
 const pose=asset.poses.find(p=>p.id===asset.presentation.defaultPose),joint="middle-proximal-l";
 const probe={...pose,id:"finger-probe",bones:{...pose.bones,[joint]:{...pose.bones[joint],angleDeg:(pose.bones[joint]?.angleDeg??0)+10}}};asset.poses=[pose,probe];
 for(const scale of scales){
  const pair=[pose,probe].map(p=>evaluate(asset,{kind:"pose",pose:p.id},{kind:"scale",scale:{denominator:scale}}).shapes);
  const moved=(id:string)=>Math.max(...["elevation","front","plan"].map(v=>{const parts=pair.map(s=>s[v].find(e=>e.shape.id===id).rings.flat());return Math.max(...parts[0].map((p,i)=>Math.hypot(p.x-parts[1][i].x,p.y-parts[1][i].y)));}));
  const distal=scale===200?"middle-middle":"middle-distal",left=moved(distal+"-l"),right=moved(distal+"-r");
  if(left<.002||right>1e-8)throw Error(JSON.stringify({slug,scale,left,right}));
  console.log(slug,scale,"left tip movement mm",1000*left,"opposite mm",1000*right);
 }
}
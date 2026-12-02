/** 🐄 Compare independent native contours and planted anchors across all six drawing styles. */
import {dir,out,join,readFileSync} from "./animal-rig";
import {cases} from "./animal-transfer-probe";
import {evaluateDrawing} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
for(const [slug,id] of cases){
 const a=JSON.parse(readFileSync(join(dir,slug,"🔣️.json"),"utf8")).asset;
 if(process.argv.includes("--candidate")&&slug==="dairy-cow")for(const v of a.anchors.filter(x=>x.id.startsWith("contact-hock-"))){v.x=-.048;v.y=-.0802;}
 if(process.argv.includes("--candidate"))a.clips[a.clips.findIndex(k=>k.id===id)]=JSON.parse(readFileSync(join(out,slug+"-plant.json"),"utf8"));
 const c=a.clips.find(x=>x.id===id);
 for(const style of ["realistic","aquarell","manga","retro","goofy","futuristic"]){
  if(process.argv.includes("--realistic")&&style!=="realistic")continue;
  const styling=style==="realistic"?undefined:{style:JSON.parse(readFileSync(join(dir,"..","🎭️styles",style,"🔣️.json"),"utf8")).style,rendition:JSON.parse(readFileSync(join(dir,slug,"🎭️styles",style,"🔣️.json"),"utf8")).rendition};
  let min=0,where="",gap=0,body=0,part='';
  for(let i=0;i<=Math.ceil(c.durationS*12);i++){
   const t=Math.min(c.durationS,i/12),q=evaluateDrawing(a,{kind:"clip",clip:id,timeS:t},{kind:"scale",scale:{denominator:50}},styling);
   for(const s of q.shapes.elevation.filter(s=>s.shape.role==="body")){const lo=Math.min(...s.rings.flat().map(p=>p.y));if(lo<body){body=lo;part=s.shape.id+"@"+t.toFixed(2);}}
   const contacts=c.contacts.filter(s=>t>=s.fromS&&t<s.toS).map(s=>a.anchors.find(x=>x.id===s.anchor));
   for(const anchor of contacts){
    const shapes=q.shapes.elevation.filter(s=>s.shape.bone===anchor.bone&&!s.shape.groundProjection);
    if(!shapes.length)continue;
    const low=Math.min(...shapes.flatMap(s=>s.rings.flat().map(p=>p.y)));
    if(low<min){min=low;where=anchor.id+"@"+t.toFixed(2);}if(Number.isFinite(low))gap=Math.max(gap,low);
   }
  }
  console.log(slug,style,+(min*1000).toFixed(1),where,+(gap*1000).toFixed(1),+(body*1000).toFixed(1),part);
 }
}
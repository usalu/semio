import {dir,out,clamp,position,native,limb,measure,readFileSync,writeFileSync,readdirSync,join,sampleClip,solveChain,Vector3} from "./animal-rig";
import {rhythm} from "./animal-rhythm";
const results=[];
for(const slug of readdirSync(dir).sort()){
 const a=JSON.parse(readFileSync(join(dir,slug,"🔣️.json"),"utf8")).asset;
 for(const c of a.clips.filter(c=>c.loop&&c.rootMotion==="plant")){
  const before=rhythm(a,c),support=measure(a,c);let best=before,chosen=c;
  for(const mode of ["flight","stance","all"]){
   const cc=structuredClone(c);
   cc.keys.forEach((k,i)=>{
    const next=cc.keys[i+1]?.t??cc.durationS;
    const contacts=cc.contacts.filter(s=>s.fromS<=(k.t+next)/2&&s.toS>(k.t+next)/2);
    if(mode==="all"||(mode==="flight")===(!contacts.length))k.ease="smooth";
   });
   const m=rhythm(a,cc),co=measure(a,cc);
   if(m.maxChange<best.maxChange*.95&&co.worst<support.worst+.004&&co.height<support.height+.005&&m.clearance>before.clearance*.85) {best=m;chosen=cc;}
  }
  if(chosen!==c){
   chosen.advanceM=+(sampleClip(a,chosen,c.durationS-1e-8).root.x-sampleClip(a,chosen,0).root.x).toFixed(5);
   writeFileSync(join(out,"ease-"+slug+"-"+c.id+".json"),JSON.stringify({original:c,clip:chosen}));
   console.log(slug,c.id,before.maxChange,best.maxChange);
  }
  results.push({slug,id:c.id,before,after:best,changed:chosen!==c});
 }
}
writeFileSync(join(out,"ease-results.json"),JSON.stringify(results,null,2));

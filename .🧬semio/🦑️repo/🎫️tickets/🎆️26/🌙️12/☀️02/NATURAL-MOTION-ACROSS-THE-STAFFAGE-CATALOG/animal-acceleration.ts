import {dir,out,clamp,position,native,limb,measure,readFileSync,writeFileSync,readdirSync,join,sampleClip,solveChain,Vector3} from "./animal-rig";
const results=[];for(const slug of readdirSync(dir).sort()){
 const a=JSON.parse(readFileSync(join(dir,slug,"🔣️.json"),"utf8")).asset;
 for(const c of a.clips.filter(c=>c.loop&&c.rootMotion==="plant")){
  const dt=c.durationS/96,legs=a.anchors.filter(a=>c.contacts.some(q=>q.anchor===a.id));let worst=0,peak;
  for(let i=0;i<96;i++){
   const t=i*dt,[l,m,r]=[-dt,0,dt].map(h=>native(a,c,t+h));
   for(const leg of legs){
    const p=m.point(leg),acc=l.point(leg).add(r.point(leg)).addScaledVector(p,-2).multiplyScalar(1/dt**2),mag=acc.length();
    if(mag>worst){
     const periodic=(u)=>[u-c.durationS,u,u+c.durationS];
     const joints=c.contacts.filter(s=>s.anchor===leg.id);
     const edge=Math.min(...joints.flatMap(s=>[...periodic(s.fromS),...periodic(s.toS)].map(v=>Math.abs(v-t))));
     peak={slug,clip:c.id,t,leg:leg.id,active:m.s.contacts.includes(leg.id),gapToSupportEdge:edge,dt,acc:mag,height:p.y,rootY:[l,m,r].map(s=>s.s.root.y),keys:c.keys.filter(k=>Math.abs(k.t-t)<2*dt).map(k=>k.t)};
     worst=mag;
    }
   }
  }
  results.push(peak);console.log(slug,c.id,peak);
 }
}
writeFileSync(join(out,"animal-acc.json"),JSON.stringify(results,null,2));
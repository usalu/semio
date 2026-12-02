import {dir,out,clamp,position,native,limb,measure,readFileSync,writeFileSync,readdirSync,join,sampleClip,solveChain,Vector3} from "./animal-rig";
import {rhythm} from "./animal-rhythm";
const results=[];
for(const slug of readdirSync(dir).sort()){
 const asset=JSON.parse(readFileSync(join(dir,slug,"🔣️.json"),"utf8")).asset;
 for(const c of asset.clips.filter(c=>c.loop&&c.rootMotion==="plant")){
  const before=rhythm(asset,c),support=measure(asset,c);
  let score=before.maxChange,best=c,bmet=before,bcontact=support;
  for(const window of [.025,.045,.065]){
   const cc=structuredClone(c);
   for(const key of cc.keys){
    const t=key.t;
    for(const a of asset.anchors.filter(a=>c.contacts.some(q=>q.anchor===a.id))){
     const spans=c.contacts.filter(q=>q.anchor===a.id);
     const phaseDist=Math.min(...spans.flatMap(q=>[-c.durationS,0,c.durationS].map(off=>Math.max(0,q.fromS+off-t,t-q.toS-off))));
     const blend=Math.min(1,phaseDist/(c.durationS*.08));
     if(blend<.001)continue;
     const offsets=native(asset,c,t).s.offsets;
     const smooth=[-2,-1,0,1,2].map(n=>native(asset,c,t+n*c.durationS*window).s.offsets);
     const bones=Object.fromEntries(asset.rig.bones.map(b=>[b.id,b]));
     for(const id of limb(a,bones)){
      for(const field of ["angleDeg","abductionDeg"]){
       const average=smooth.reduce((sum,o,j)=>sum+[1,4,6,4,1][j]*o[id][field],0)/16;
       const delta=clamp(average-offsets[id][field],-15,15)*blend;
       if(Math.abs(delta)<.03)continue;
       key.bones??={};key.bones[id]={...key.bones[id],[field]:+(offsets[id][field]+delta).toFixed(4)};
      }
     }
    }
   }
   const m=rhythm(asset,cc),co=measure(asset,cc);
   if(m.maxChange<score*.97&&m.maxSpeed<=before.maxSpeed*1.03&&m.clearance>before.clearance*.83&&co.worst<=support.worst+.002&&co.height<=support.height+.003){
    score=m.maxChange;best=cc;bmet=m;bcontact=co;
   }
  }
  for(const fraction of [.45,.55]){
   const cc=structuredClone(c),period=c.durationS;
   for(const a of asset.anchors.filter(a=>c.contacts.some(q=>q.anchor===a.id))){
    const spans=c.contacts.filter(q=>q.anchor===a.id).flatMap(q=>[-period,0,period].map(offset=>[q.fromS+offset,q.toS+offset]));
    const ids=limb(a,Object.fromEntries(asset.rig.bones.map(b=>[b.id,b])));
    for(const key of cc.keys){
     if(spans.some(([from,to])=>key.t>=from-1e-8&&key.t<=to+1e-8))continue;
     const l=Math.max(...spans.map(s=>s[1]).filter(x=>x<key.t)),r=Math.min(...spans.map(s=>s[0]).filter(x=>x>key.t));
     const u=(key.t-l)/(r-l),end=native(asset,c,r).s.offsets,start=native(asset,c,l).s.offsets,
      mid=native(asset,c,l+fraction*(r-l)).s.offsets,step=Math.min(.01*period,.1*(r-l));
     const before=native(asset,c,l-step).s.offsets,after=native(asset,c,r+step).s.offsets;
     for(const id of ids)for(const field of ["angleDeg","abductionDeg"]){
      const A=start[id][field],B=end[id][field],M=mid[id][field];
      const m0=clamp((A-before[id][field])*(r-l)/step,-65,65),m1=clamp((after[id][field]-B)*(r-l)/step,-65,65);
      const H=x=>A*(2*x**3-3*x*x+1)+B*(-2*x**3+3*x*x)+m0*(x**3-2*x*x+x)+m1*(x**3-x*x);
      const val=H(u)+(M-H(fraction))*((u*(1-u))/(fraction*(1-fraction)))**2;
      if(Math.abs(val-native(asset,c,key.t).s.offsets[id][field])<.03)continue;
      key.bones??={};key.bones[id]={...key.bones[id],[field]:+val.toFixed(4)};
     }
    }
   }
   const m=rhythm(asset,cc),co=measure(asset,cc);
   if(m.maxChange<score*.93&&m.maxSpeed<=before.maxSpeed*1.03&&m.clearance>before.clearance*.75&&co.worst<=support.worst+.004&&co.height<=support.height+.005){score=m.maxChange;best=cc;bmet=m;bcontact=co;}
  }
  const end=sampleClip(asset,best,c.durationS-1e-8),start=sampleClip(asset,best,0);
  const closed=+(end.root.x-start.root.x).toFixed(5);
  if(Math.abs(closed-best.advanceM)>.0001)best={...best,advanceM:closed};
  console.log(slug,c.id,before.maxChange.toFixed(1),score.toFixed(1));
  if(best!==c)writeFileSync(join(out,`swing-${slug}-${c.id}.json`),JSON.stringify({original:c,clip:best}));
  results.push({slug,id:c.id,before,after:bmet,support:bcontact,changed:c!==best});writeFileSync(join(out,"swing-results.json"),JSON.stringify(results,null,2));
 }
}

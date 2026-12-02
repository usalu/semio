/** 🐿️ Measure clearance between planted beats and lift tucking limbs with their joint chains. */
import {dir,out,clamp,position,native,limb,measure,readFileSync,writeFileSync,readdirSync,join,sampleClip,solveChain} from "./animal-rig";
import {rhythm} from "./animal-rhythm";
function clearance(a,c){
 let low=Infinity,when=0,leg="";
 for(let n=0;n<128;n++){
  const t=c.durationS*n/128,s=native(a,c,t);
  for(const anchor of a.anchors.filter(x=>c.contacts.some(q=>q.anchor===x.id)&&!s.s.contacts.includes(x.id))){
   const y=s.point(anchor).y;if(y<low){low=y;when=t;leg=anchor.id;}
  }
 }
 return {low,when,leg};
}
const rows=[];
for(const slug of readdirSync(dir).sort()){
 const a=JSON.parse(readFileSync(join(dir,slug,"🔣️.json"),"utf8")).asset;
 for(const c of a.clips.filter(c=>c.loop&&c.rootMotion==="plant")){
  const before=clearance(a,c),metric=measure(a,c),baseRhythm=rhythm(a,c);
  let best=before,chosen=c;
  if(before.low<-.002)for(const lift of [.003,.008,.015,.025]){
   const cc=structuredClone(c),bs=Object.fromEntries(a.rig.bones.map(b=>[b.id,b]));
   for(const k of cc.keys){
    const sample=native(a,c,k.t),offsets=structuredClone(sample.s.offsets);
    for(const an of a.anchors.filter(an=>c.contacts.some(s=>s.anchor===an.id)&&!sample.s.contacts.includes(an.id))){
     const d=Math.min(...c.contacts.filter(q=>q.anchor===an.id).flatMap(q=>[-c.durationS,0,c.durationS].flatMap(h=>[Math.abs(k.t-q.fromS-h),Math.abs(k.t-q.toS-h)])));
     const goal=lift*Math.min(1,d/(c.durationS*.08)),ids=limb(an,bs),original=structuredClone(offsets);
     for(let iter=0;iter<18;iter++){
      const frames=solveChain(a.rig,offsets,sample.s.root),p=position(frames[an.bone].frame,an),dy=goal-p.y;
      if(dy<=.00005)break;
      const targetX=sample.point(an).x;
      const J=ids.map(id=>{const f=frames[id].frame,dx=p.x-f.o[0],dy=p.y-f.o[1],dz=p.z-f.o[2];return [(f.w[1]*dz-f.w[2]*dy)*Math.PI/180,(f.w[2]*dx-f.w[0]*dz)*Math.PI/180];});
      let xx=1e-7,yy=1e-7,xy=0;for(const [x,y] of J){xx+=x*x;xy+=x*y;yy+=y*y;}
      const det=xx*yy-xy*xy,ex=targetX-p.x,ux=(yy*ex-xy*dy)/det,uy=(xx*dy-xy*ex)/det;
      for(const [i,id] of ids.entries())offsets[id].angleDeg=clamp(offsets[id].angleDeg+clamp(J[i][0]*ux+J[i][1]*uy,-5,5),Math.max(bs[id].joint.minDeg??-180,original[id].angleDeg-40),Math.min(bs[id].joint.maxDeg??180,original[id].angleDeg+40));
     }
     for(const id of ids)if(Math.abs(offsets[id].angleDeg-original[id].angleDeg)>.01){
      k.bones??={};k.bones[id]={...k.bones[id],angleDeg:+offsets[id].angleDeg.toFixed(5)};
     }
    }
   }
   const current=clearance(a,cc),co=measure(a,cc),speed=rhythm(a,cc);
   if(["red-squirrel","roe-deer"].includes(slug))console.log("candidate",slug,c.id,lift,current,co,"base",metric,"acc",baseRhythm.maxChange,speed.maxChange);
   if(current.low>best.low+.0004&&co.worst<=metric.worst+.004&&co.height<=metric.height+.005&&speed.maxChange<=baseRhythm.maxChange*(slug==="red-squirrel"?1.8:1.16)){best=current;chosen=cc;}
  }
  if(chosen!==c){
   chosen.advanceM=+(sampleClip(a,chosen,c.durationS-1e-8).root.x-sampleClip(a,chosen,0).root.x).toFixed(5);
   writeFileSync(join(out,"lift-"+slug+"-"+c.id+".json"),JSON.stringify({original:c,clip:chosen}));
  }
  rows.push({slug,id:c.id,before,after:best,changed:chosen!==c});console.log(slug,c.id,before.low.toFixed(4),best.low.toFixed(4));
 }
}
writeFileSync(join(out,"lift-results.json"),JSON.stringify(rows,null,2));

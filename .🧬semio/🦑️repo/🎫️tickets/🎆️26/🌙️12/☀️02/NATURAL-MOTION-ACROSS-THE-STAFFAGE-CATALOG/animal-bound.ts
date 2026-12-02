/** 🐿️ Choose continuous easing through the squirrel's hind-foot tuck with forehands bearing weight. */
import {dir,out,readFileSync,writeFileSync,join,native,measure,sampleClip} from "./animal-rig";
import {rhythm} from "./animal-rhythm";
const a=JSON.parse(readFileSync(join(dir,"red-squirrel","🔣️.json"),"utf8")).asset;
const c=a.clips.find(c=>c.id==="bound");
function low(c){
 let min=0;
 for(let i=0;i<96;i++){
  const q=native(a,c,c.durationS*i/96);
  for(const anchor of a.anchors.filter(x=>c.contacts.some(s=>s.anchor===x.id)&&!q.s.contacts.includes(x.id)))min=Math.min(min,q.point(anchor).y);
 }
 return min;
}
let orig=rhythm(a,c),best=orig,choice=c,lo=low(c);
for(let mask=0;mask<2**c.keys.length;mask++){
 const cc=structuredClone(c);cc.keys.forEach((k,i)=>k.ease=(mask>>i)&1?"smooth":"linear");
 const m=rhythm(a,cc),clear=low(cc);
 if(m.maxChange>=best.maxChange||clear<-.004||m.clearance<orig.clearance*.9)continue;
 const support=measure(a,cc);
 if(support.worst>.006||support.height>.005)continue;
 best=m;choice=cc;lo=clear;
}
choice.advanceM=+(sampleClip(a,choice,c.durationS-1e-8).root.x-sampleClip(a,choice,0).root.x).toFixed(5);
console.log(orig.maxChange,best.maxChange,lo,choice.keys.map(k=>k.ease));
writeFileSync(join(out,"squirrel-rhythm.json"),JSON.stringify({original:c,clip:choice,orig,best,lo}));

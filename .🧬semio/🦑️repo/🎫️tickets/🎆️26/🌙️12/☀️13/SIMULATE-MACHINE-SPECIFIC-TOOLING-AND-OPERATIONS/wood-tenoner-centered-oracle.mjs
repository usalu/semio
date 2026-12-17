import assert from 'node:assert/strict';import {Box3,Vector3} from 'three';
const f=await Bun.file(import.meta.dir+'/wood-tenoner-centered.json').json(),eps=1e-9,vec=a=>new Vector3(...a),box=(x,d)=>new Box3(vec(x[0]).add(d),vec(x[1]).add(d)),eq=(a,b)=>Math.abs(a-b)<eps,vol=b=>{let v=b.getSize(new Vector3());return v.x*v.y*v.z},same=(a,b)=>a.min.distanceTo(b.min)<eps&&a.max.distanceTo(b.max)<eps;
function oracle(row){const d=vec(row.shift??[0,0,0]),stock=box(f.stock,d),m={...f.machine,...row.machine},q={...f.tenon,...row.tenon},bed=box(m.bed,d),fence=box(m.fence,d),clamp=box(m.clamp,d),guard=box(m.guard,d),v=new Vector3(m.feed,0,0),moved=stock.clone().translate(v),s=stock.getSize(new Vector3());
 if((row.material??f.material)!=='Timber'||!(row.certified??f.certified))return {result:'Material'};
 if(!(q.width>0&&q.width<s.y&&q.cheekDepth>0&&2*q.cheekDepth<s.z))return {result:'Core'};
 if(!(q.length>0&&s.x-q.length>=m.minimumShoulder))return {result:'Shoulder'};
 if(!Number.isFinite(q.grainAngle)||Math.abs(q.grainAngle)>.5236)return {result:'Grain'};
 if(!(m.feed>=q.length&&m.feed<=m.feedLimit))return {result:'Feed'};
 if(!eq(bed.max.z,stock.min.z)||bed.min.x>stock.min.x||bed.max.x<moved.max.x||bed.min.y>stock.min.y||bed.max.y<stock.max.y)return {result:'Bed'};
 if(!eq(fence.max.y,stock.min.y)||fence.min.x>stock.min.x||fence.max.x<stock.max.x-q.length||fence.min.z>stock.min.z||fence.max.z<stock.max.z)return {result:'Fence'};
 if(!eq(clamp.min.z,stock.max.z)||clamp.min.x<stock.min.x||clamp.max.x>stock.max.x-q.length||clamp.min.y<stock.min.y||clamp.max.y>stock.max.y)return {result:'Clamp'};
 const y=(s.y-q.width)/2,cut=stock.max.x-q.length,core=new Box3(new Vector3(cut,stock.min.y+y,stock.min.z+q.cheekDepth),new Vector3(stock.max.x,stock.max.y-y,stock.max.z-q.cheekDepth)),lo=stock.min,hi=stock.max;
 const expected=[new Box3(new Vector3(cut,lo.y,lo.z),new Vector3(hi.x,core.min.y,hi.z)),new Box3(new Vector3(cut,core.max.y,lo.z),new Vector3(hi.x,hi.y,hi.z)),new Box3(new Vector3(cut,core.min.y,lo.z),new Vector3(hi.x,core.max.y,core.min.z)),new Box3(new Vector3(cut,core.min.y,core.max.z),new Vector3(hi.x,core.max.y,hi.z))].map(b=>b.translate(v));
 let heads=m.heads.map(h=>box(h,d));if(!heads.every(h=>guard.containsBox(h)))return {result:'Guard'};if(heads.length!==4||!heads.every((h,i)=>same(h,expected[i])))return {result:'Heads'};
 let swept=stock.clone().union(moved),clampSweep=clamp.clone().union(clamp.clone().translate(v));if((row.occupied??[]).some(o=>{let b=box(o,d);return b.intersectsBox(guard)||b.intersectsBox(swept)||b.intersectsBox(clampSweep)}))return {result:'Collision'};
 const removed=heads.reduce((sum,h)=>sum+vol(h),0),original=vol(stock);return {result:'Ok',original,removed,remaining:original-removed,core:core.clone().translate(d.clone().negate())};}
for(const row of f.cases){let r=oracle(row);assert.equal(r.result,row.expect,row.id);if(r.result==='Ok'){assert(Math.abs(r.original-f.expected.originalVolume)<eps,row.id);assert(Math.abs(r.removed-f.expected.removedVolume)<eps,row.id);assert(Math.abs(r.remaining-f.expected.remainingVolume)<eps,row.id);assert(same(r.core,box(f.expected.core,new Vector3())),row.id)}}console.log('Independent Three.js centered tenoner oracle: '+f.cases.length+' cases passed.');

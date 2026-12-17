import assert from 'node:assert/strict';
import {Box3, Vector3, CylinderGeometry, ConeGeometry, Matrix4} from 'three';
const f=await Bun.file(import.meta.dir+'/hollow-chisel-mortiser.json').json(),eps=1e-9;
const vec=a=>new Vector3(...a), box=b=>new Box3(vec(b[0]),vec(b[1])), shiftBox=(b,d)=>box(b).translate(d), near=(a,b)=>Math.abs(a-b)<eps;
function oracle(row){
 const d=vec(row.shift??[0,0,0]),s=shiftBox(f.stock,d),p=vec(row.datum??f.datum).add(d),c={...f.cut,...row.cut},m={...f.machine,...row.machine};
 const table=shiftBox(m.table,d),fence=shiftBox(m.fence,d),clamp=shiftBox(m.clamp,d);
 if(row.timber===false)return {result:'Timber'};
 if(row.face===false||!near(p.z,s.max.z))return {result:'Face'};
 if(!(c.width>0&&c.length>=c.width&&c.depth>0&&m.chiselSide>0&&m.chiselInner>0&&m.chiselInner<m.chiselSide&&near(c.width,m.chiselSide)&&m.augerDiameter>0&&m.augerDiameter<m.chiselInner))return {result:'Chisel'};
 if(m.pilotInset<0||m.pilotInset>=c.depth||m.pilotInset+m.augerLength>m.headBottomOffset||m.tipHeight<=0||m.augerLength<m.tipHeight||m.augerLength<c.depth-m.pilotInset||m.chiselLength<c.depth||m.headBottomOffset<m.chiselLength)return {result:'Pilot'};
 if(m.stroke<c.depth+m.approach||m.indexTravel<c.length-c.width||m.headBottomOffset<c.depth)return {result:'Stroke'};
 if(p.x-s.min.x<m.minEdge||s.max.x-(p.x+c.length)<m.minEdge||p.y-c.width/2-s.min.y<m.minEdge||s.max.y-p.y-c.width/2<m.minEdge||s.max.z-c.depth-s.min.z<m.minWeb)return {result:'Web'};
 if(row.support===false||!near(table.max.z,s.min.z)||table.min.x>s.min.x||table.max.x<s.max.x||table.min.y>s.min.y||table.max.y<s.max.y||!near(fence.max.y,s.min.y)||fence.max.x<s.max.x||fence.min.x>s.min.x||fence.max.z<=s.min.z||fence.min.z>=s.max.z||!near(clamp.min.z,s.max.z)||clamp.max.x<=s.min.x||clamp.min.x>=s.max.x||clamp.max.y<=s.min.y||clamp.min.y>=s.max.y)return {result:'Support'};
 const floor=s.max.z-c.depth, delta=c.length-c.width,n=Math.max(1,Math.ceil(delta/c.width));if(n>4095)return {result:'Invalid'};const xs=delta===0?[p.x+c.width/2]:Array.from({length:n+1},(_,i)=>p.x+c.width/2+delta*i/n);
 const outer=[],walls=[],tipBounds=[],augerBounds=[],head=[];
 for(const x of xs){
  const h=c.width/2,inner=m.chiselInner/2, wall=(c.width-m.chiselInner)/2;
  const bounds=(a,b)=>new Box3(new Vector3(...a),new Vector3(...b));
  outer.push(bounds([x-h,p.y-h,floor],[x+h,p.y+h,s.max.z]));
  for(const [a,b] of [[[x-h,p.y-h,floor],[x-h+wall,p.y+h,floor+m.chiselLength]],[[x+h-wall,p.y-h,floor],[x+h,p.y+h,floor+m.chiselLength]],[[x-inner,p.y-h,floor],[x+inner,p.y-h+wall,floor+m.chiselLength]],[[x-inner,p.y+h-wall,floor],[x+inner,p.y+h,floor+m.chiselLength]]])walls.push(bounds(a,b));
  const tip=floor+m.pilotInset, tipCenter=tip+m.tipHeight/2;
  const rotate=new Matrix4().makeRotationX(-Math.PI/2);
  const cone=new ConeGeometry(m.augerDiameter/2,m.tipHeight,32).applyMatrix4(rotate).translate(x,p.y,tipCenter);cone.computeBoundingBox();tipBounds.push(cone.boundingBox.clone());cone.dispose();
  const cylinder=new CylinderGeometry(m.augerDiameter/2,m.augerDiameter/2,m.augerLength-m.tipHeight,32).applyMatrix4(rotate).translate(x,p.y,tip+m.tipHeight+(m.augerLength-m.tipHeight)/2);cylinder.computeBoundingBox();augerBounds.push(cylinder.boundingBox.clone());cylinder.dispose();
  const half=vec(m.headSize).multiplyScalar(0.5),bottom=floor+m.headBottomOffset;head.push(bounds([x-half.x,p.y-half.y,bottom],[x+half.x,p.y+half.y,s.max.z+m.approach+m.headBottomOffset+m.headSize[2]]));
 }
 const finalCut=new Box3(new Vector3(p.x,p.y-c.width/2,floor),new Vector3(p.x+c.length,p.y+c.width/2,s.max.z));
 for(const b of [...tipBounds,...augerBounds]){if(b.min.x<finalCut.min.x-eps||b.max.x>finalCut.max.x+eps||b.min.y<finalCut.min.y-eps||b.max.y>finalCut.max.y+eps||b.min.z<floor-eps)return {result:'Pilot'};}
 const toolSweep=new Box3(new Vector3(p.x,p.y-c.width/2,floor),new Vector3(p.x+c.length,p.y+c.width/2,s.max.z+m.approach+Math.max(m.chiselLength,m.pilotInset+m.augerLength)));
 const headSweep=head.reduce((a,b)=>a.union(b),new Box3().makeEmpty());
 if((row.obstacles??[]).map(b=>shiftBox(b,d)).some(b=>b.intersectsBox(s))||[table,fence,clamp,...(row.obstacles??[]).map(b=>shiftBox(b,d))].some(b=>b.intersectsBox(toolSweep)||b.intersectsBox(headSweep)))return {result:'Obstruction'};
 let union=0;for(let i=0;i<outer.length;i++){union+=outer[i].getSize(new Vector3()).x*c.width*c.depth;if(i){const overlap=outer[i-1].clone().intersect(outer[i]);if(!overlap.isEmpty())union-=overlap.getSize(new Vector3()).x*c.width*c.depth;}}
 assert(near(union,c.length*c.width*c.depth));assert.equal(walls.length,xs.length*4);assert(tipBounds.every(b=>b.min.z>=floor-eps));
 return {result:'Ok',volume:union,bounds:finalCut.min.clone().sub(d).toArray().concat(finalCut.max.clone().sub(d).toArray()),plunges:xs.length};
}
const results=new Map();for(const row of f.cases){const got=oracle(row);assert.equal(got.result,row.expect,row.id+' '+JSON.stringify(got));results.set(row.id,got)}
assert.deepEqual(results.get('nominal').bounds,results.get('translated').bounds.map((x,i)=>Math.abs(x-results.get('nominal').bounds[i])<eps?results.get('nominal').bounds[i]:x));assert(near(results.get('nominal').volume,0.05*0.012*0.06));assert.equal(results.get('square').plunges,1);console.log('Hollow chisel: '+f.cases.length+' independent Three.js cases passed.');

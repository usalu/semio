import assert from "node:assert/strict";
import {Box3,Vector2,Vector3,Triangle,ShapeUtils} from "three";
const f=await Bun.file(import.meta.dir+"/cnc-router-peck-bore.json").json(),eps=1e-9,vec=x=>new Vector3(...x),box=(x,shift)=>new Box3(vec(x[0]),vec(x[1])).translate(shift);
function oracle(row){
 const shift=vec(row.shift??[0,0,0]),stock=box(row.stock??f.stock,shift),p=vec(row.datum??f.datum).add(shift),d={...f.drill,...row.drill},m={...f.machine,...row.machine},h={...f.support,...row.support},occupied=(row.occupied??[]).map(b=>box(b,shift));
 if(stock.isEmpty()||stock.max.x<=stock.min.x||stock.max.y<=stock.min.y||stock.max.z<=stock.min.z||![stock.min.x,stock.min.y,stock.min.z,stock.max.x,stock.max.y,stock.max.z,p.x,p.y,p.z].every(Number.isFinite)||occupied.some(b=>b.isEmpty()))return {result:"Invalid"};
 if((row.material??f.material)!=="Timber")return {result:"Material"};
 if(Math.abs(p.z-stock.max.z)>eps)return {result:"Datum"};
 if(![d.radius,d.depth,d.pointAngle,d.fluteLength,d.peckDepth,d.chipClearance].every(x=>Number.isFinite(x)&&x>0)||d.pointAngle>=Math.PI||d.chipClearance>=m.approach)return {result:"Cut"};
 const tip=d.radius/Math.tan(d.pointAngle/2),count=Math.ceil(d.depth/d.peckDepth);
 if(!Number.isFinite(tip)||tip>=d.depth||!Number.isFinite(count)||count<1||count>64)return {result:"Cut"};
 if(![m.minimumWeb,m.minimumEdge].every(x=>Number.isFinite(x)&&x>0)||stock.max.z-d.depth-stock.min.z<m.minimumWeb||p.x-d.radius-stock.min.x<m.minimumEdge||stock.max.x-p.x-d.radius<m.minimumEdge||p.y-d.radius-stock.min.y<m.minimumEdge||stock.max.y-p.y-d.radius<m.minimumEdge)return {result:"Web"};
 const bed=box(h.bed,shift),cups=h.cups.map(c=>new Vector2(c[0]+shift.x,c[1]+shift.y));
 if(!h.vacuumConfirmed||!h.extractionConfirmed||bed.isEmpty()||!(m.cupRadius>0&&m.bedWidth>0&&m.bedDepth>0)||Math.abs(bed.max.z-stock.min.z)>eps||bed.min.x>stock.min.x||bed.max.x<stock.max.x||bed.min.y>stock.min.y||bed.max.y<stock.max.y||bed.max.x-bed.min.x>m.bedWidth+eps||bed.max.y-bed.min.y>m.bedDepth+eps)return {result:"Support"};
 for(let i=0;i<3;i++){let c=cups[i];if(c.x-m.cupRadius<stock.min.x||c.x+m.cupRadius>stock.max.x||c.y-m.cupRadius<stock.min.y||c.y+m.cupRadius>stock.max.y)return {result:"Support"};for(let j=0;j<i;j++)if(c.distanceTo(cups[j])<=2*m.cupRadius)return {result:"Support"}}
 const tri=new Triangle(...cups.map(c=>new Vector3(c.x,c.y,0))),v=new Vector3();if(tri.getArea()<=eps/2||!tri.getBarycoord(new Vector3(p.x,p.y,0),v)||Math.min(v.x,v.y,v.z)<=eps)return {result:"Support"};
 if(!Number.isFinite(m.stroke)||!Number.isFinite(m.approach)||m.approach<=0||m.stroke<d.depth+m.approach||d.fluteLength<d.depth)return {result:"Stroke"};
 if(![m.colletRadius,m.colletHeight,m.colletBottomOffset,m.spindleRadius,m.spindleHeight,m.spindleBottomOffset,...m.hoodSize,...m.hoodOffset].every(Number.isFinite)||m.hoodSize.some(v=>v<=0)||m.colletRadius<d.radius||m.spindleRadius<m.colletRadius||m.colletHeight<=0||m.spindleHeight<=0)return {result:"Rig"};
 const tipLow=p.z-d.depth,tipHigh=p.z+m.approach;
 const swept=(r,base,height)=>new Box3(new Vector3(p.x-r,p.y-r,tipLow+base),new Vector3(p.x+r,p.y+r,tipHigh+base+height));
 const cutter=swept(d.radius,0,d.fluteLength),collet=swept(m.colletRadius,m.colletBottomOffset,m.colletHeight),spindle=swept(m.spindleRadius,m.spindleBottomOffset,m.spindleHeight);
 const hood=new Box3(new Vector3(p.x+m.hoodOffset[0]-m.hoodSize[0]/2,p.y+m.hoodOffset[1]-m.hoodSize[1]/2,tipLow+m.hoodOffset[2]-m.hoodSize[2]/2),new Vector3(p.x+m.hoodOffset[0]+m.hoodSize[0]/2,p.y+m.hoodOffset[1]+m.hoodSize[1]/2,tipHigh+m.hoodOffset[2]+m.hoodSize[2]/2));
 const atLow=(s)=>new Box3(s.min.clone(),s.max.clone().setZ(s.max.z-(tipHigh-tipLow)));
 if(collet.min.z<=p.z||spindle.min.z<=p.z||hood.min.z<=p.z||!atLow(collet).intersectsBox(atLow(spindle))||!atLow(spindle).intersectsBox(atLow(hood)))return {result:"Rig"};
 if(occupied.some(o=>[stock,cutter,collet,spindle,hood].some(b=>b.intersectsBox(o))))return {result:"Obstruction"};
 const n=4096,polygon=Array.from({length:n},(_,i)=>new Vector2(d.radius*Math.cos(i*2*Math.PI/n),d.radius*Math.sin(i*2*Math.PI/n))),area=Math.abs(ShapeUtils.area(polygon)),volume=area*(d.depth-2*tip/3),analytic=Math.PI*d.radius*d.radius*(d.depth-2*tip/3);
 const route=[tipHigh];for(let i=1;i<=count;i++){route.push(p.z-Math.min(i*d.peckDepth,d.depth));route.push(i===count?tipHigh:p.z+d.chipClearance)}
 assert(Math.abs(volume-analytic)<analytic*1e-6);return {result:"Ok",volume,route,tip};
}
let outcomes=new Map();for(const row of f.cases){let got=oracle(row);assert.equal(got.result,row.expect,row.id+" "+JSON.stringify(got));outcomes.set(row.id,got)}
assert(Math.abs(outcomes.get("nominal").volume-outcomes.get("translated").volume)<1e-16);assert.equal(outcomes.get("nominal").route.length,9);assert(outcomes.get("nominal").route.slice(2,-1).filter((_,i)=>i%2===0).every(z=>z>f.datum[2]));
console.log("Independent Three.js CNC peck bore: "+f.cases.length+" cases passed.");

import assert from "node:assert/strict";
import {Box3,Vector2,Vector3,ShapeUtils} from "three";
const fixture=await Bun.file(new URL("./sliding-miter-cut.json",import.meta.url)).json(),eps=1e-9;
const bounds=([lo,hi])=>new Box3(new Vector3(...lo),new Vector3(...hi)),polygonArea=points=>{const tris=ShapeUtils.triangulateShape(points,[]);return tris.reduce((sum,[a,b,c])=>sum+Math.abs(points[b].clone().sub(points[a]).cross(points[c].clone().sub(points[a])))/2,0)};
function clip(poly,n,limit,keepLow){const out=[];for(let i=0;i<poly.length;i++){const a=poly[i],b=poly[(i+1)%poly.length],da=a.dot(n)-limit,db=b.dot(n)-limit,inside=x=>keepLow?x<=0:x>=0;if(inside(da))out.push(a);if(inside(da)!==inside(db))out.push(a.clone().lerp(b,da/(da-db)));}return out;}
function plan(r){
 const {stock,material,certified,station,fence,angle,tool:t,occupied}=r;
 if(material!=="timber"||!certified||![...stock.flat(),station,fence,angle,...Object.values(t).flat()].every(Number.isFinite)||Object.values(t).flat().some(v=>typeof v!=="number"))return;
 const [lo,hi]=stock,size=bounds(stock).getSize(new Vector3());
 if(Math.min(size.x,size.y,size.z)<=eps||Object.entries(t).filter(([k])=>!["lowerAngle","raiseAngle","feedStart","feedEnd"].includes(k)).flatMap(([,v])=>Array.isArray(v)?v:[v]).some(v=>v<=eps))return;
 if(Math.abs(fence-hi[1])>eps||size.z>t.maxCutDepth||size.y>t.maxCutWidth||angle<0||angle>t.maxMiterAngle||t.feedEnd<=t.feedStart||t.feedEnd-t.feedStart>t.slideTravel||t.lowerAngle>=t.raiseAngle||t.raiseAngle>0||t.lowerAngle< -Math.PI/2)return;
 const normal=new Vector2(Math.cos(angle),-Math.sin(angle)),tangent=new Vector2(Math.sin(angle),Math.cos(angle)),origin=new Vector2(station,(lo[1]+hi[1])/2),plane=origin.dot(normal),half=t.kerf/2;
 const corners=[new Vector2(lo[0],lo[1]),new Vector2(hi[0],lo[1]),new Vector2(hi[0],hi[1]),new Vector2(lo[0],hi[1])];
 const xAt=(y,offset)=> (plane+offset-normal.y*y)/normal.x;
 const left=Math.min(xAt(lo[1],-half),xAt(hi[1],-half)),right=Math.max(xAt(lo[1],half),xAt(hi[1],half));
 if(left-lo[0]<t.minClamp||hi[0]-right<t.minOffcut)return;
 const cutT=[lo[1],hi[1]].flatMap(y=>[-half,half].map(offset=>new Vector2(xAt(y,offset),y).sub(origin).dot(tangent)));
 if(t.feedStart>Math.min(...cutT)-t.bladeClearance||t.feedEnd<Math.max(...cutT)+t.bladeClearance)return;
 const lowZ=lo[2]+t.pivotHeight+t.armLength*Math.sin(t.lowerAngle),highZ=lo[2]+t.pivotHeight+t.armLength*Math.sin(t.raiseAngle);
 if(lowZ-t.radius>=lo[2]-t.bladeClearance||highZ-t.radius<=hi[2]+t.bladeClearance||lowZ+t.radius<=hi[2]+t.bladeClearance)return;
 const plateA=clip(corners,normal,plane-half,true),plateB=clip(corners,normal,plane+half,false);if(plateA.length<3||plateB.length<3)return;
 const volumes=[polygonArea(plateA)*size.z,polygonArea(plateB)*size.z],removed=size.x*size.y*size.z-volumes[0]-volumes[1];
 const raiseShift=t.armLength*(Math.cos(t.raiseAngle)-Math.cos(t.lowerAngle)),tlo=t.feedStart-t.radius,thi=t.feedEnd+raiseShift+t.radius,guard=new Box3(new Vector3(-half-t.guardClearance-t.guardThickness,tlo,hi[2]+t.guardClearance),new Vector3(half+t.guardClearance+t.guardThickness,thi,highZ+t.radius+t.guardThickness));
 const pivotOffset=t.armLength*Math.cos(t.lowerAngle),armSweep=new Box3(new Vector3(-t.armWidth/2,t.feedStart-pivotOffset,lowZ),new Vector3(t.armWidth/2,t.feedEnd+Math.max(0,raiseShift),lo[2]+t.pivotHeight));
 if(t.bedLength<size.x||t.bedWidth<size.y+t.fenceThickness||t.slotLength<thi-tlo+2*t.slotClearance||t.slotWidth<t.kerf+2*t.slotClearance||t.fenceOpening<t.kerf+2*t.slotClearance)return;
 for(const y of [lo[1],hi[1]])if(xAt(y,-t.slotWidth/2)<=lo[0]+eps||xAt(y,t.slotWidth/2)>=hi[0]-eps)return;
 for(const y of [hi[1],hi[1]+t.fenceThickness])if(xAt(y,-t.fenceOpening/2)<=lo[0]+t.clampSize[0]+eps||xAt(y,t.fenceOpening/2)>=hi[0]-eps)return;
 const bedMinX=(lo[0]+hi[0]-t.bedLength)/2,bedMaxX=bedMinX+t.bedLength,bedMinY=(lo[1]+hi[1]-t.bedWidth)/2,bedMaxY=bedMinY+t.bedWidth;
 const slotMid=(tlo+thi)/2;for(const n of [-t.slotWidth/2,t.slotWidth/2])for(const q of [slotMid-t.slotLength/2,slotMid+t.slotLength/2]){const pt=origin.clone().addScaledVector(normal,n).addScaledVector(tangent,q);if(pt.x<bedMinX||pt.x>bedMaxX||pt.y<bedMinY||pt.y>bedMaxY)return;}
 const clamp=bounds([[lo[0],hi[1],lo[2]],[lo[0]+t.clampSize[0],hi[1]+t.clampSize[1],lo[2]+t.clampSize[2]]]),fenceBox=bounds([[lo[0],fence,lo[2]],[hi[0],fence+t.fenceThickness,lo[2]+t.fenceHeight]]);
 const toLocal=o=>{const local=new Box3();for(const x of [o.min.x,o.max.x])for(const y of [o.min.y,o.max.y])for(const z of [o.min.z,o.max.z]){const v=new Vector2(x,y).sub(origin);local.expandByPoint(new Vector3(v.dot(normal),v.dot(tangent),z));}return local;};
 const bladeSweep=new Box3(new Vector3(-half,tlo,lowZ-t.radius),new Vector3(half,thi,highZ+t.radius));
 if([clamp,fenceBox].some(o=>toLocal(o).expandByScalar(eps).intersectsBox(guard)||toLocal(o).expandByScalar(eps).intersectsBox(armSweep))||toLocal(clamp).expandByScalar(eps).intersectsBox(bladeSweep))return;
 for(const raw of occupied){const o=bounds(raw);if(o.isEmpty()||raw.flat().some(v=>!Number.isFinite(v))||o.clone().expandByScalar(eps).intersectsBox(bounds(stock))||o.clone().expandByScalar(eps).intersectsBox(clamp)||o.clone().expandByScalar(eps).intersectsBox(fenceBox))return;
  const local=toLocal(o).expandByScalar(eps);if(local.intersectsBox(guard)||local.intersectsBox(armSweep))return;
  if(local.intersectsBox(bladeSweep))return;
 }
 return {volumes,removed};
}
for(const row of fixture.cases){const parent=row.from?fixture.cases.find(x=>x.id===row.from):row,out=plan({...parent,...row,tool:{...parent.tool,...row.tool}});assert.equal(Boolean(out),row.accepted,row.id);if(out){assert(Math.abs(out.removed-row.expected.removed)<1e-12,row.id);for(let i=0;i<2;i++)assert(Math.abs(out.volumes[i]-row.expected.volumes[i])<1e-12,row.id);}}
console.log("Three.js verified "+fixture.cases.length+" sliding miter cases.");

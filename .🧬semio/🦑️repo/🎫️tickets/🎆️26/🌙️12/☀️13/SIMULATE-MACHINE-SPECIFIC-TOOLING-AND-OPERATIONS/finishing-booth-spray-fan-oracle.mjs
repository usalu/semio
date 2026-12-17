import assert from "node:assert/strict";
import {Box3, Plane, Ray, ShapeUtils, Vector2, Vector3} from "three";

const sample=await Bun.file(new URL("./finishing-booth-spray-fan.json",import.meta.url)).json();
const v=a=>new Vector3(...a);
const box=(b,d)=>new Box3(...b.map(v)).translate(d);
const near=(a,b)=>Math.abs(a-b)<1e-10;
const good=x=>Number.isFinite(x)&&x>0;
const inRange=(x,min,max)=>x>=min&&x<=max;

function oracle(row) {
  const d=v(row.shift??[0,0,0]),stock=box(row.stock??sample.stock,d);
  const point=v(row.datum??sample.datum).add(d),m={...sample.settings,...row.settings},s={...sample.setup,...row.setup};
  const booths=box(s.booth,d), support=box(s.support,d);
  if((row.material??sample.material)!=="Timber")return {result:"Material"};
  if(stock.isEmpty()||support.isEmpty()||booths.isEmpty())return {result:"Invalid"};
  if(!s.ventilated||!s.maskConfirmed||!s.surfaceClean)return {result:"Setup"};
  if(!inRange(m.width,.1,2)||!inRange(m.depth,.1,2)||!inRange(m.film,.00002,.00025)
     ||!inRange(m.recoatTime,1800,86400)||!inRange(m.surfaceGrit,100,400)||!Number.isInteger(m.surfaceGrit))
    return {result:"Settings"};
  if(s.priorCoatOverlaps&&!(s.secondsSincePriorCoat>=m.recoatTime))return {result:"Recoat"};
  if(!near(point.z,stock.max.z))return {result:"Datum"};
  if(![m.standoff,m.fanDepth,m.overlap,m.gunSpeed,...m.bodySize,...m.cupSize].every(good)
     ||!(m.fanAngle>0&&m.fanAngle<Math.PI))return {result:"Tool"};

  const plane=new Plane().setFromNormalAndCoplanarPoint(new Vector3(0,0,1),point);
  const nozzle=point.clone().setZ(stock.max.z+m.standoff);
  const sin=Math.sin(m.fanAngle/2),cos=Math.cos(m.fanAngle/2);
  const left=new Ray(nozzle,new Vector3(-sin,0,-cos)).intersectPlane(plane,new Vector3());
  const right=new Ray(nozzle,new Vector3(sin,0,-cos)).intersectPlane(plane,new Vector3());
  const fanWidth=left.distanceTo(right);
  if(m.overlap>=fanWidth)return {result:"Tool"};
  if(m.width<fanWidth)return {result:"Footprint"};
  const lanes=1+Math.ceil((m.width-fanWidth)/(fanWidth-m.overlap));
  if(lanes>512)return {result:"Tool"};

  const min=point.clone().add(new Vector3(-m.width/2,-m.depth/2,0));
  const max=point.clone().add(new Vector3(m.width/2,m.depth/2,0));
  const mask=new Box3(min.clone().add(new Vector3(0,-m.fanDepth,0)),max.clone().add(new Vector3(0,m.fanDepth,0)));
  const guarded=new Box3(stock.min.clone().add(new Vector3(1e-6,1e-6,0)),stock.max.clone().add(new Vector3(-1e-6,-1e-6,0)));
  if(!guarded.containsBox(mask))return {result:"Footprint"};
  if(!near(support.max.z,stock.min.z)||!["x","y"].every(k=>support.min[k]<=stock.min[k]&&support.max[k]>=stock.max[k]))return {result:"Support"};

  const starts=[],ends=[];
  const pitch=lanes===1?0:(m.width-fanWidth)/(lanes-1);
  for(let i=0;i<lanes;i++){
    const xx=min.x+fanWidth/2+i*pitch;
    starts.push(new Vector3(xx,min.y-m.fanDepth/2,nozzle.z));
    ends.push(new Vector3(xx,max.y+m.fanDepth/2,nozzle.z));
  }
  assert(pitch<=fanWidth-m.overlap+1e-12);
  const dryTravel=new Box3().setFromPoints([...starts,...ends]);
  const sweep=(size,raise)=>{
    const extra=v(size).multiplyScalar(.5);
    return new Box3(dryTravel.min.clone().sub(extra).setZ(nozzle.z+raise),dryTravel.max.clone().add(extra).setZ(nozzle.z+raise+size[2]));
  };
  const hardware=[sweep(m.bodySize,0),sweep(m.cupSize,m.bodySize[2]),new Box3(mask.min.clone(),mask.max.clone().setZ(nozzle.z))];
  const size=booths.getSize(new Vector3());
  if(size.x>m.boothWidth+1e-10||size.y>m.boothDepth+1e-10||!booths.containsBox(stock)||!hardware.every(b=>booths.containsBox(b)))return {result:"Booth"};
  if((row.occupied??[]).map(b=>box(b,d)).some(b=>hardware.some(h=>b.intersectsBox(h))))return {result:"Obstruction"};
  const contour=[[min.x,min.y],[max.x,min.y],[max.x,max.y],[min.x,max.y]].map(p=>new Vector2(...p));
  const area=ShapeUtils.area(contour);
  return {result:"Ok",lanes,area,filmVolume:area*m.film,fanWidth};
}
for(const row of sample.cases){
  const got=oracle(row);
  assert.equal(got.result,row.expect,row.id);
  for(const [key,value] of Object.entries(row.reference??{})) assert(near(got[key],value),row.id+" "+key);
}
console.log("Finishing Booth spray fan: "+sample.cases.length+" independent Three.js projection and fixture cases passed.");

for(const row of sample.coverage.cases){
  const shift=v(row.shift??[0,0,0]), stamp=box(sample.coverage.filmBounds,shift);
  const delay=row.prior.reduce((required,coat)=>{
    const earlier=box(coat.bounds,shift);
    if(!near(earlier.min.z,stamp.min.z))return required;
    const intersection=stamp.clone().intersect(earlier).getSize(new Vector3());
    return intersection.x>0&&intersection.y>0?Math.max(required,coat.recoat):required;
  },0);
  assert.equal(Number.isFinite(row.elapsed)&&row.elapsed>=delay,row.ok,row.id);
}
console.log("Finishing Booth spray fan: "+sample.coverage.cases.length+" independent Three.js prior-coat cases passed.");

import assert from "node:assert/strict";import {Box3,Vector3} from "three";
const fixture=await Bun.file(new URL("./angle-grinder-parting.json",import.meta.url)).json(),eps=1e-9,box=([a,b])=>new Box3(new Vector3(...a),new Vector3(...b));
function plan(r){
 const {stock,material,certified,station,feed:[start,end],tool:t,occupied}=r,[lo,hi]=stock,size=box(stock).getSize(new Vector3());
 const dims=["wheelRadius","kerf","maxCutDepth","exposure","maxTravel","minClamp","minOffcut","approachClearance","guardThickness","guardHalfWidth","spindleRadius","spindleReach","clampLength","clampHeight","clampOverhang"];
 if(material!=="mildSteel"||!certified||![...stock.flat(),station,start,end,...t.bodySize,...t.bodyOffset,...t.handleSize,...t.handleOffset].every(Number.isFinite)||Math.min(size.x,size.y,size.z)<=eps||dims.some(k=>!Number.isFinite(t[k])||t[k]<=eps)||[...t.bodySize,...t.handleSize].some(x=>x<=eps))return;
 if(t.exposure>=t.wheelRadius||t.exposure<=size.z+eps||size.z>t.maxCutDepth||t.spindleRadius>=t.wheelRadius||t.spindleReach<=t.kerf/2||end<=start||end-start>t.maxTravel||t.guardHalfWidth<=t.kerf/2+eps)return;
 const left=station-t.kerf/2,right=station+t.kerf/2,chord=Math.sqrt(t.exposure*(2*t.wheelRadius-t.exposure));
 if(left-lo[0]<t.minClamp||hi[0]-right<t.minOffcut||lo[0]+t.clampLength>=left-eps||start+chord+t.approachClearance>lo[1]-eps||end-chord-t.approachClearance<hi[1]+eps)return;
 const z=hi[2]+t.wheelRadius-t.exposure,guardR=t.wheelRadius+t.guardThickness;
 const sweep=(xmin,xmax,ymin,ymax,zmin,zmax)=>new Box3(new Vector3(xmin,start+ymin,zmin),new Vector3(xmax,end+ymax,zmax));
 const wheel=sweep(left,right,-t.wheelRadius,t.wheelRadius,z-t.wheelRadius,z+t.wheelRadius);
 const guard=sweep(station-t.guardHalfWidth,station+t.guardHalfWidth,-guardR,guardR,z,z+guardR);
 const spindle=sweep(right,station+t.spindleReach,-t.spindleRadius,t.spindleRadius,z-t.spindleRadius,z+t.spindleRadius);
 const mounted=(o,sz)=>sweep(station+o[0]-sz[0]/2,station+o[0]+sz[0]/2,o[1]-sz[1]/2,o[1]+sz[1]/2,z+o[2]-sz[2]/2,z+o[2]+sz[2]/2);
 const body=mounted(t.bodyOffset,t.bodySize),handle=mounted(t.handleOffset,t.handleSize);
 const local=(o,sz)=>box([o.map((v,i)=>v-sz[i]/2),o.map((v,i)=>v+sz[i]/2)]);
 const spindleLocal=box([[t.kerf/2,-t.spindleRadius,-t.spindleRadius],[t.spindleReach,t.spindleRadius,t.spindleRadius]]);
 const clamp=box([[lo[0]-t.clampOverhang,lo[1],hi[2]],[lo[0]+t.clampLength,hi[1],hi[2]+t.clampHeight]]);
 if(guard.min.z<=hi[2]+eps||body.clone().expandByScalar(eps).intersectsBox(guard)||handle.clone().expandByScalar(eps).intersectsBox(guard)||![wheel,guard,spindle,body,handle].every(b=>!b.isEmpty())||[spindle,body,handle].some(b=>b.clone().expandByScalar(eps).intersectsBox(box(stock)))||[wheel,guard,spindle,body,handle].some(b=>b.clone().expandByScalar(eps).intersectsBox(clamp))||!local(t.bodyOffset,t.bodySize).intersectsBox(local(t.handleOffset,t.handleSize))||!spindleLocal.intersectsBox(local(t.bodyOffset,t.bodySize)))return;
 for(const raw of occupied){const o=box(raw);if(o.isEmpty()||raw.flat().some(v=>!Number.isFinite(v))||[box(stock),clamp,wheel,guard,spindle,body,handle].some(b=>b.clone().expandByScalar(eps).intersectsBox(o)))return;}
 const volumes=[(left-lo[0])*size.y*size.z,(hi[0]-right)*size.y*size.z];return {volumes,removed:t.kerf*size.y*size.z,axis:[1,0,0]};
}
for(const row of fixture.cases){const parent=row.from?fixture.cases.find(x=>x.id===row.from):row,out=plan({...parent,...row,tool:{...parent.tool,...row.tool}});assert.equal(Boolean(out),row.accepted,row.id);if(out){assert(Math.abs(out.removed-row.expected.removed)<1e-12,row.id);for(let i=0;i<2;i++)assert(Math.abs(out.volumes[i]-row.expected.volumes[i])<1e-12,row.id);assert.deepEqual(out.axis,[1,0,0]);}}
console.log("Three.js verified "+fixture.cases.length+" abrasive parting cases.");

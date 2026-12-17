import assert from "node:assert/strict";import {Box3,Vector3} from "three";
const fixture=await Bun.file(new URL("./wall-saw-panel.json",import.meta.url)).json(),eps=1e-9,box=([a,b])=>new Box3(new Vector3(...a),new Vector3(...b));
function plan(r){
 const {stock,material,certified,station,front,feed:[start,end],tool:t,rail:[railLow,railHigh],anchors,supports,occupied}=r,[lo,hi]=stock,size=box(stock).getSize(new Vector3());
 if(material!=="concrete"||!certified||![...stock.flat(),station,front,start,end,railLow,railHigh,...anchors].every(Number.isFinite)||Object.values(t).some(v=>!Number.isFinite(v)||v<=eps)||Math.min(size.x,size.y,size.z)<=eps)return;
 if(Math.abs(front-lo[1])>eps||t.guardWidth<=t.kerf+2*eps||t.exposure>=t.bladeRadius||t.exposure<=size.y+eps||size.y>t.maxCutDepth||t.spindleRadius>=t.bladeRadius||end<=start||railHigh<=railLow||railHigh-railLow>t.railLength||anchors.length!==2)return;
 const left=station-t.kerf/2,right=station+t.kerf/2,chord=Math.sqrt(t.exposure*(2*t.bladeRadius-t.exposure));if(left-lo[0]<t.minimumSide||hi[0]-right<t.minimumSide||start+chord+eps>lo[2]||end-chord-eps<hi[2])return;
 if(start-t.carriageHeight/2<railLow+eps||end+t.carriageHeight/2>railHigh-eps||Math.abs(anchors[0]-anchors[1])<t.bracketHeight+eps)return;
 const railX=station-t.railOffset,railY=lo[1]-t.railStandOff,centerY=lo[1]+t.exposure-t.bladeRadius;
 if(railX-t.railWidth/2<=lo[0]||railX+t.railWidth/2>=left||railY>=centerY||t.railOffset<=t.guardWidth/2+Math.max(t.railWidth,t.carriageWidth)/2+eps)return;
 const wheel=box([[left,centerY-t.bladeRadius,start-t.bladeRadius],[right,centerY+t.bladeRadius,end+t.bladeRadius]]);
 const guard=box([[station-t.guardWidth/2,centerY-t.bladeRadius-t.guardThickness,start-t.bladeRadius-t.guardThickness],[station+t.guardWidth/2,lo[1]-t.guardClearance,end+t.bladeRadius+t.guardThickness]]);
 const railBox=box([[railX-t.railWidth/2,railY-t.railWidth/2,railLow],[railX+t.railWidth/2,railY+t.railWidth/2,railHigh]]);
 const carriageY=(railY+centerY)/2,carriage=box([[railX-t.carriageWidth/2,carriageY-t.carriageDepth/2,start-t.carriageHeight/2],[railX+t.carriageWidth/2,carriageY+t.carriageDepth/2,end+t.carriageHeight/2]]);
 const spindle=box([[railX,centerY-t.spindleRadius,start-t.spindleRadius],[left,centerY+t.spindleRadius,end+t.spindleRadius]]);
 if(guard.min.y>=guard.max.y||guard.max.y>=lo[1]-eps||carriage.max.y>=lo[1]-eps||railBox.max.y>=lo[1]-eps||spindle.max.y>=lo[1]-eps||!carriage.intersectsBox(railBox)||!carriage.intersectsBox(spindle)||carriage.clone().expandByScalar(eps).intersectsBox(guard)||railBox.clone().expandByScalar(eps).intersectsBox(guard))return;
 const brackets=anchors.map(z=>box([[railX-t.bracketOffset,railY,z-t.bracketHeight/2],[railX-t.bracketOffset+t.bracketWidth,lo[1],z+t.bracketHeight/2]]));
 if(brackets.some(b=>b.min.x<=lo[0]||b.max.x>=left||b.min.z<=lo[2]||b.max.z>=hi[2]||!b.clone().expandByScalar(eps).intersectsBox(railBox)||b.clone().expandByScalar(eps).intersectsBox(carriage)||b.clone().expandByScalar(eps).intersectsBox(wheel)||b.clone().expandByScalar(eps).intersectsBox(guard)||b.clone().expandByScalar(eps).intersectsBox(spindle)))return;
 if(supports.length!==2)return;const pads=supports.map(box);
 for(const pad of pads)if(pad.isEmpty()||Math.abs(pad.min.y-hi[1])>eps||pad.max.y<=hi[1]+eps||pad.min.x<lo[0]||pad.max.x>hi[0]||pad.min.z<lo[2]||pad.max.z>hi[2]||pad.max.x-pad.min.x<t.minimumSupportWidth||pad.max.z-pad.min.z<t.minimumSupportHeight)return;
 if(!pads.some(p=>p.max.x<left-eps)||!pads.some(p=>p.min.x>right+eps))return;
 const rig=[wheel,guard,railBox,carriage,spindle,...brackets];if(pads.some(p=>rig.some(x=>x.clone().expandByScalar(eps).intersectsBox(p))))return;
 for(const raw of occupied){const o=box(raw);if(o.isEmpty()||raw.flat().some(v=>!Number.isFinite(v))||[box(stock),...pads,...rig].some(x=>x.clone().expandByScalar(eps).intersectsBox(o)))return;}
 return {volumes:[(left-lo[0])*size.y*size.z,(hi[0]-right)*size.y*size.z],removed:t.kerf*size.y*size.z};
}
for(const row of fixture.cases){const parent=row.from?fixture.cases.find(x=>x.id===row.from):row,out=plan({...parent,...row,tool:{...parent.tool,...row.tool}});assert.equal(Boolean(out),row.accepted,row.id);if(out){assert(Math.abs(out.removed-row.expected.removed)<1e-12,row.id);for(let i=0;i<2;i++)assert(Math.abs(out.volumes[i]-row.expected.volumes[i])<1e-12,row.id);}}
console.log("Three.js verified "+fixture.cases.length+" independently supported panel cases.");

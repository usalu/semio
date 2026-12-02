/** 🥅 Whole-mesh sweep of the swing blockers against the tape, the trunk and the net fabric. */
import {readFileSync} from "node:fs";
import {BufferGeometry,Float32BufferAttribute,Matrix4} from "three";
import {MeshBVH} from "three-mesh-bvh";
import {VERTEX_STRIDE} from "@semio-tech/framework-3d-js/model/viewer";
import {clipKey,loadFigure,placementInto,poseFigure} from "../../../../../../../🎓️teaching/🏐️volleyball/🔨️modules/🧍️figures/🟦️.ts";
import {sampleTimeline} from "../../../../../../../🎓️teaching/🏐️volleyball/🔨️modules/🎞️snapshot/🟦️.ts";
import {techniqueTimeline} from "../../../../../../../🎓️teaching/🏐️volleyball/🌐️site/🎯️targets/⚛️react/🔨️modules/🔌️library/🎯️technique-demo/🟦️.ts";
const read=p=>JSON.parse(readFileSync(p,"utf8"));
const techniques=read("🎓️teaching/🏐️volleyball/🗂️catalog/🎯️techniques/🔣️.json").techniques;
const geometry=coords=>new BufferGeometry().setAttribute("position",new Float32BufferAttribute(coords,3));
for (const discipline of ["indoor","beach"] as const) {
 const name=discipline==="indoor"?"volleyball-player":"beach-volleyball-player";
 const {asset}=read("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/"+name+"/🔣️.json");
 const model=await loadFigure({asset,clips:["ready-stance","crossover-left","swing-block-close","swing-block-jump","block-jump","shuffle-left"]});
 const rows=new Map();
 for (const [i,p] of model.scene.primitives.entries()) {
  if(p.mode!=="triangles")continue;
  if(model.skinned[i])throw Error("Expected rigid primitives");
  const row=model.rowOfPrimitive[i],part=rows.get(row)??{row,bone:model.surfaceOf[p.materialIndex]?.bone,points:[]};
  for(let k=p.indexStart;k<p.indexStart+p.indexCount;k++){
   const j=model.scene.indices[k]*VERTEX_STRIDE;
   part.points.push(...model.scene.vertices.subarray(j,j+3));
  }
  rows.set(row,part);
 }
 const parts=[...rows.values()].map(({row,bone,points})=>{const mesh=geometry(points),tree=new MeshBVH(mesh);mesh.boundsTree=tree;return{row,bone,mesh,tree};});
 const trunk=parts.filter(p=>/^(chest|torso|pelvis|head|thigh-[lr])$/.test(p.bone));
 const arms=parts.filter(p=>/^(forearm|hand|fingers|middle|index)-[lr]$/.test(p.bone));
 const nets=[2.24,2.43].map(h=>({h,tree:new MeshBVH(geometry([0,h,-5,0,h,5,0,h-1,5,0,h,-5,0,h-1,5,0,h-1,-5]))}));
 for(const technique of techniques.filter(t=>t.family==="block"&&t.discipline.includes(discipline))){
  const timeline=techniqueTimeline(technique,discipline),meet=timeline.events[0].timeS,hits=new Map(), sample=(key,t)=>{const a=hits.get(key)??[];a.push(t);hits.set(key,a);};
  const takeoff=timeline.players[0].keys.find(k=>k.clip.endsWith("jump")).timeS;
  for(let frame=0;frame<=Math.ceil(timeline.durationS*120);frame++){
   const t=frame/120,snapshot=sampleTimeline(timeline,t);
   for(const p of snapshot.players){
    const place=new Float32Array(16),matrices=new Float32Array(model.rigidNodes.length*16);
    placementInto(place,0,p.position.x,p.position.y,p.position.z,p.facingRad);
    const primary=model.clips.get(clipKey(p.clip,p.mirror)),blend=p.blend?model.clips.get(clipKey(p.blend.clip,p.blend.mirror)):null;
    poseFigure(model,primary,p.clipTimeS,blend,p.blend?.clipTimeS??0,p.blend?.weight??0,place,0,matrices,0,new Float32Array(model.jointRows*16),0);
    const pose=new Map(parts.map(part=>[part.row,new Matrix4().fromArray(matrices,part.row*16)]));
    for(const net of nets)for(const part of parts)if(net.tree.intersectsGeometry(part.mesh,pose.get(part.row)))sample("net-"+net.h+"/"+part.bone,t);
    if(p.clip==="swing-block-close" || p.clip==="swing-block-jump" && t<meet-0.09)
      for(const arm of arms)for(const body of trunk)if(body.tree.intersectsGeometry(arm.mesh,pose.get(body.row).clone().invert().multiply(pose.get(arm.row))))sample(arm.bone+"/"+body.bone,t);
   }
  }
  const tally=[...hits].map(([key,v])=>[key,v.length,+(v[0]-takeoff).toFixed(3),+(v.at(-1)-takeoff).toFixed(3)]);
  console.log(technique.id,discipline,{frames:Math.ceil(timeline.durationS*120)+1,hits:tally});
  if (tally.length) throw Error("A blocker intersects the fabric or sweeps through its trunk or thighs");
 }
}

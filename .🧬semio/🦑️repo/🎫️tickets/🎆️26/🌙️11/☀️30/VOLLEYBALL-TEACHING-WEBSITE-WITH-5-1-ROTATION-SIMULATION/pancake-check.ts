import { readFileSync } from "node:fs";
import { Matrix4, Triangle, Vector3 } from "three";
import { VERTEX_STRIDE } from "@semio-tech/framework-3d-js/model/viewer";
import { clipKey, loadFigure, placementInto, poseFigure } from "../../../../../../../🎓️teaching/🏐️volleyball/🔨️modules/🧍️figures/🟦️.ts";
import { sampleTimeline } from "../../../../../../../🎓️teaching/🏐️volleyball/🔨️modules/🎞️snapshot/🟦️.ts";
import { techniqueTimeline } from "../../../../../../../🎓️teaching/🏐️volleyball/🌐️site/🎯️targets/⚛️react/🔨️modules/🔌️library/🎯️technique-demo/🟦️.ts";
const read = path => JSON.parse(readFileSync(path, "utf8"));
const catalog = read("🎓️teaching/🏐️volleyball/🗂️catalog/🎯️techniques/🔣️.json");
for(const discipline of ["indoor","beach"] as const) {
  const name = discipline === "beach" ? "beach-volleyball-player" : "volleyball-player";
  const {asset} = read("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/"+name+"/🔣️.json");
  const figure = await loadFigure({asset,clips:["pancake","ready-stance"]});
  const timeline = techniqueTimeline(catalog.techniques.find(t=>t.id==="dig-pancake"), discipline);
  const meet = timeline.events[0].timeS;
  let low = Infinity, atHand = Infinity, minHand = Infinity, maxHand = -Infinity, nameLow = "", timeLow = 0;
  const ball = sampleTimeline(timeline,meet).ball.position;
  const centre = new Vector3(ball.x,ball.y,ball.z);
  for(const time of [...Array.from({length:Math.ceil(timeline.durationS*60)},(_,i)=>i/60),meet]){
    const p = sampleTimeline(timeline,time).players[0];
    const matrix = new Matrix4(), point = new Vector3(), place = new Float32Array(16), matrices = new Float32Array(figure.rigidNodes.length * 16);
    placementInto(place,0,p.position.x,p.position.y,p.position.z,p.facingRad);
    const primary = figure.clips.get(clipKey(p.clip,p.mirror)), blend = p.blend && figure.clips.get(clipKey(p.blend.clip,p.blend.mirror));
    poseFigure(figure,primary,p.clipTimeS,blend ?? null,p.blend?.clipTimeS ?? 0,p.blend?.weight ?? 0,place,0,matrices,0,new Float32Array(figure.jointRows*16),0);
    for(const [i,surface] of figure.scene.primitives.entries()){
      if(surface.mode!=="triangles") continue;
      if(figure.skinned[i]) throw Error("Weighted surface requires skinning");
      matrix.fromArray(matrices,figure.rowOfPrimitive[i]*16);
      const bone = figure.surfaceOf[surface.materialIndex]?.bone;
      if(time===meet && bone==="hand-r") {
        const tri = new Triangle();
        for(let j=surface.indexStart;j<surface.indexStart+surface.indexCount;j+=3){
          for(const [offset,v] of [tri.a,tri.b,tri.c].entries()) v.fromArray(figure.scene.vertices,figure.scene.indices[j+offset]*VERTEX_STRIDE).applyMatrix4(matrix);
          atHand=Math.min(atHand,tri.closestPointToPoint(centre,point).distanceTo(centre));
        }
      }
      for(let k=surface.vertexStart;k<surface.vertexStart+surface.vertexCount;k++){
        point.fromArray(figure.scene.vertices,k*VERTEX_STRIDE).applyMatrix4(matrix);
        if(point.y<low){low=point.y;nameLow=bone;timeLow=time;}
        if(time===meet && bone==="hand-r"){
          minHand=Math.min(minHand,point.y);maxHand=Math.max(maxHand,point.y);
        }

      }
    }
  }
  const before=sampleTimeline(timeline,meet-0.016).ball.position.y, after=sampleTimeline(timeline,meet+0.016).ball.position.y;
  console.log(discipline,{meet,low,nameLow,timeLow,atHand,minHand,maxHand,ball:ball.y,radius:timeline.ball.radiusM,before,after});
  if(!(low>=0 && minHand<0.004 && Math.abs(atHand-timeline.ball.radiusM)<0.004 && before>ball.y && after>ball.y)) process.exitCode=1;
}

import { readFileSync } from "node:fs";
import { Matrix4, Triangle, Vector3 } from "three";
import { VERTEX_STRIDE } from "@semio-tech/framework-3d-js/model/viewer";
import { clipKey, loadFigure, placementInto, poseFigure } from "../../../../../../../🎓️teaching/🏐️volleyball/🔨️modules/🧍️figures/🟦️.ts";
import { sampleTimeline } from "../../../../../../../🎓️teaching/🏐️volleyball/🔨️modules/🎞️snapshot/🟦️.ts";
import { techniqueTimeline } from "../../../../../../../🎓️teaching/🏐️volleyball/🌐️site/🎯️targets/⚛️react/🔨️modules/🔌️library/🎯️technique-demo/🟦️.ts";
const read = path => JSON.parse(readFileSync(path, "utf8"));
const catalog = read("🎓️teaching/🏐️volleyball/🗂️catalog/🎯️techniques/🔣️.json");
const discipline = "indoor";
const {asset} = read("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/volleyball-player/🔣️.json");
const figure = await loadFigure({asset,scale:200,clips:["pokey","ready-stance"]});
const timeline = techniqueTimeline(catalog.techniques.find(t=>t.id==="attack-pokey"),discipline);
const meet = timeline.events[0].timeS;
const sample = sampleTimeline(timeline,meet);
const ball = sample.ball.position, centre = new Vector3(ball.x,ball.y,ball.z);
const p = sample.players[0];
const matrix = new Matrix4(), point = new Vector3(), place = new Float32Array(16), matrices = new Float32Array(figure.rigidNodes.length * 16);
placementInto(place,0,p.position.x,p.position.y,p.position.z,p.facingRad);
const primary = figure.clips.get(clipKey(p.clip,p.mirror));
poseFigure(figure,primary,p.clipTimeS,null,0,0,place,0,matrices,0,new Float32Array(figure.jointRows*16),0);
const closest = new Map<string,number>();
for(const [i,surface] of figure.scene.primitives.entries()) {
  if(surface.mode!=="triangles") continue;
  const bone = figure.surfaceOf[surface.materialIndex]?.bone;
  matrix.fromArray(matrices,figure.rowOfPrimitive[i]*16);
  const tri = new Triangle();
  for(let k=surface.indexStart;k<surface.indexStart+surface.indexCount;k+=3){
    for(const [index,v] of [tri.a,tri.b,tri.c].entries()) {
      v.fromArray(figure.scene.vertices,figure.scene.indices[k+index]*VERTEX_STRIDE).applyMatrix4(matrix);
    }
    tri.closestPointToPoint(centre,point);
    closest.set(bone,Math.min(closest.get(bone)??Infinity,point.distanceTo(centre)));
  }
}
const radius=timeline.ball.radiusM;
console.log(p.clip, meet, radius, [...closest].sort((a,b)=>a[1]-b[1]).slice(0,4));
if(p.clip!=="pokey" || Math.abs(closest.get("fingers-r")!-radius)>0.004 || Math.min(...closest.values())<radius-0.004) throw Error("Ball misses or penetrates the rendered knuckles");

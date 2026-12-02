import { readFileSync, writeFileSync } from "node:fs";
import { Matrix4, Triangle, Vector3 } from "three";
import { VERTEX_STRIDE } from "@semio-tech/framework-3d-js/model/viewer";
import { evaluate } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { deriveClips } from "../../../../../../../🎓️teaching/🏐️volleyball/🔨️modules/🎬️rally/📋️clips/🧮️derive/🟦️.ts";
import { clipKey, loadFigure, placementInto, poseFigure } from "../../../../../../../🎓️teaching/🏐️volleyball/🔨️modules/🧍️figures/🟦️.ts";
import { sampleTimeline } from "../../../../../../../🎓️teaching/🏐️volleyball/🔨️modules/🎞️snapshot/🟦️.ts";
import { techniqueTimeline } from "../../../../../../../🎓️teaching/🏐️volleyball/🌐️site/🎯️targets/⚛️react/🔨️modules/🔌️library/🎯️technique-demo/🟦️.ts";
const read = path => JSON.parse(readFileSync(path, "utf8"));
const catalog = "🎓️teaching/🏐️volleyball/🗂️catalog/🎞️clips/🧮️derived/🔣️.json";
const techniques = read("🎓️teaching/🏐️volleyball/🗂️catalog/🎯️techniques/🔣️.json").techniques;
for (const discipline of ["indoor", "beach"] as const) {
const assetId = discipline === "beach" ? "beach-volleyball-player" : "volleyball-player";
const path = `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/${assetId}/🔣️.json`;
const {asset} = read(path);
const figure = await loadFigure({asset, clips: ["shuffle-left", "crossover-left", "swing-block-close", "swing-block-jump", "block-jump", "ready-stance"]});
const surfaces = figure.scene.primitives.flatMap((p, i) => {
  const bone = figure.surfaceOf[p.materialIndex]?.bone ?? "";
  if (p.mode !== "triangles" || !/^(?:hand|fingers|index|middle)-[lr]$/.test(bone)) return [];
  if (figure.skinned[i]) throw Error("Weighted hand requires skinning");
  const vertices = [];
  for (let k = p.indexStart; k < p.indexStart + p.indexCount; k++) vertices.push(new Vector3().fromArray(figure.scene.vertices, figure.scene.indices[k]! * VERTEX_STRIDE));
  return [{ vertices, row: figure.rowOfPrimitive[i]! }];
});
for (const technique of techniques.filter(t => t.family==="block" && t.discipline.includes(discipline))) {
  const timeline = techniqueTimeline(technique, discipline), meet = timeline.events![0]!.timeS, radius = timeline.ball.radiusM!;
  const gap = (t: number, advance = 0) => {
    const frame = sampleTimeline(timeline, t), p = frame.players[0]!, b = frame.ball.position;
    const ball = new Vector3(b.x + advance, b.y, b.z), place = new Float32Array(16), matrices = new Float32Array(figure.rigidNodes.length * 16);
    placementInto(place, 0, p.position.x, p.position.y, p.position.z, p.facingRad);
    poseFigure(figure, figure.clips.get(clipKey(p.clip, p.mirror))!, p.clipTimeS, null, 0, 0, place, 0, matrices, 0, new Float32Array(figure.jointRows * 16), 0);
    const tri = new Triangle(), nearest = new Vector3(), matrix = new Matrix4();
    let distance = Infinity;
    for (const {vertices, row} of surfaces) {
      matrix.fromArray(matrices, row * 16);
      for (let j = 0; j < vertices.length; j += 3) {
        tri.a.copy(vertices[j]!).applyMatrix4(matrix);
        tri.b.copy(vertices[j+1]!).applyMatrix4(matrix);
        tri.c.copy(vertices[j+2]!).applyMatrix4(matrix);
        distance = Math.min(distance, tri.closestPointToPoint(ball, nearest).distanceTo(ball));
      }
    }
    return distance - radius;
  };
  if (process.argv.includes("--author") && discipline === "beach" && technique.id === "block-single-read") {
    let lo = 0, hi = 0.3;
    if (gap(meet) >= -0.001 || gap(meet, hi) <= 0) throw Error("Expected the original embedded anchor");
    for (let i = 0; i < 32; i++) {
      const dx = (hi + lo) / 2;
      if (gap(meet, dx) > 0) hi = dx;
      else lo = dx;
    }
    const doc = read(path), a = doc.asset, clip = a.clips.find(c => c.id === "block-jump");
    const hit = clip.events.find(e => e.title.en.startsWith("Ball contact"));
    const old = a.anchors.find(x => x.id === hit.target);
    const { frame } = evaluate(a, {kind:"clip",clip:clip.id,timeS:hit.t}).bones[old.bone];
    const six = n => Number(n.toFixed(6));
    const anchor = {...old, id:"block-ball-centre", x:six(old.x+hi*frame.u.x), y:six(old.y+hi*frame.v.x), z:six(old.z+hi*frame.w.x), title:{en:"Ball centre at the blocking hand",de:"Ballmittelpunkt an der Blockhand"}};
    a.anchors.push(anchor);
    hit.target = anchor.id;
    writeFileSync(path, JSON.stringify(doc,null,1)+"\n");
    const contracts = read(catalog);
    contracts.players.beach.clips[clip.id] = deriveClips({...a,clips:[clip]},contracts.hz)[clip.id];
    writeFileSync(catalog, JSON.stringify(contracts)+"\n");
    console.log({advance:hi, anchor, point:contracts.players.beach.clips[clip.id].contact});
    break;
  }
  if (process.argv.includes("--swing-calibration") && technique.id === "block-single-swing") {
    let lo = -0.02, hi = 0.02;
    for (let i=0;i<32;i++) {
      const dx = (hi+lo)/2;
      if(gap(meet,dx)>0) hi=dx; else lo=dx;
    }
    console.log("forward swing adjustment",discipline,hi);
  }
  const impact = gap(meet);
  const approach = Array.from({length:240}, (_,i) => gap(meet-(i+1)/1000));
  const rebound = Array.from({length:100}, (_,i) => gap(meet+(i+1)/1000));
  console.log(discipline, technique.id, {impact, priorMinimum:Math.min(...approach), reboundMinimum:Math.min(...rebound), radius});
  if (Math.abs(impact) > 0.0005 || Math.min(...approach, ...rebound) <= 0) throw Error("First contact must be tangent within 0.5 mm and separated on adjacent frames");
}
}

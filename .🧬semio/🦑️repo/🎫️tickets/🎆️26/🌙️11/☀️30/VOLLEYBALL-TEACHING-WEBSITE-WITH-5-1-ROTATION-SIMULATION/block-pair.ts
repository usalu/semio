import { readFileSync } from "node:fs";
import { Matrix4, Vector3 } from "three";
import { VERTEX_STRIDE } from "@semio-tech/framework-3d-js/model/viewer";
import { clipKey, loadFigure, placementInto, poseFigure } from "../../../../../../../🎓️teaching/🏐️volleyball/🔨️modules/🧍️figures/🟦️.ts";
import { sampleTimeline } from "../../../../../../../🎓️teaching/🏐️volleyball/🔨️modules/🎞️snapshot/🟦️.ts";
import { techniqueTimeline } from "../../../../../../../🎓️teaching/🏐️volleyball/🌐️site/🎯️targets/⚛️react/🔨️modules/🔌️library/🎯️technique-demo/🟦️.ts";
const read = path => JSON.parse(readFileSync(path, "utf8"));
const catalog = read("🎓️teaching/🏐️volleyball/🗂️catalog/🎯️techniques/🔣️.json");
for (const discipline of ["indoor", "beach"] as const) {
  const assetId = discipline === "beach" ? "beach-volleyball-player" : "volleyball-player";
  const { asset } = read(`🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/${assetId}/🔣️.json`);
  const figure = await loadFigure({asset, clips: ["shuffle-left", "crossover-left", "swing-block-close", "swing-block-jump", "block-jump", "ready-stance"]});
  for (const technique of catalog.techniques.filter(t => t.family === "block" && t.discipline.includes(discipline))) {
    const timeline = techniqueTimeline(technique, discipline), meet = timeline.events![0]!.timeS;
    const times = [...Array.from({length: Math.ceil(timeline.durationS * 60) + 1}, (_,i) => i / 60), meet];
    let gap = Infinity, gapTime = 0, handDistance = Infinity;
    for (const t of times) {
      const frame = sampleTimeline(timeline, t), ball = new Vector3(frame.ball.position.x, frame.ball.position.y, frame.ball.position.z);
      const bounds = frame.players.map((p, index) => {
        const matrix = new Matrix4(), point = new Vector3(), place = new Float32Array(16), matrices = new Float32Array(figure.rigidNodes.length * 16);
        placementInto(place, 0, p.position.x, p.position.y, p.position.z, p.facingRad);
        const primary = figure.clips.get(clipKey(p.clip, p.mirror))!, blend = p.blend && figure.clips.get(clipKey(p.blend.clip, p.blend.mirror));
        poseFigure(figure, primary, p.clipTimeS, blend ?? null, p.blend?.clipTimeS ?? 0, p.blend?.weight ?? 0, place, 0, matrices, 0, new Float32Array(figure.jointRows * 16), 0);
        let min = Infinity, max = -Infinity;
        for (const [i, surface] of figure.scene.primitives.entries()) {
          if (surface.mode !== "triangles") continue;
          if (figure.skinned[i]) throw Error("Weighted vertex requires skinning");
          matrix.fromArray(matrices, figure.rowOfPrimitive[i]! * 16);
          const hand = (figure.surfaceOf[surface.materialIndex]?.bone ?? "").includes("hand");
          for (let k = surface.vertexStart; k < surface.vertexStart + surface.vertexCount; k++) {
            point.fromArray(figure.scene.vertices, k * VERTEX_STRIDE).applyMatrix4(matrix);
            min = Math.min(min, point.z);
            max = Math.max(max, point.z);
            if (index === 0 && t === meet && hand) handDistance = Math.min(handDistance, point.distanceTo(ball));
          }
        }
        return {min, max};
      });
      if (bounds.length > 1 && bounds[1]!.min - bounds[0]!.max < gap) { gap = bounds[1]!.min - bounds[0]!.max; gapTime = t; }
    }
    console.log(discipline, technique.id, { frames: times.length, gap, gapTime, handDistance, ballRadius: timeline.ball.radiusM });
    if (!(gap > 0 && Math.abs(handDistance - timeline.ball.radiusM!) < 0.002)) throw Error("Expected separated bodies and a palm vertex within 2 mm of the sphere surface");
  }
}

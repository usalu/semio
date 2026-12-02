/** 🌿️ Checks the cyclic forcing, fixed plants and thermal continuity of the diurnal clips. */
import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { Vector3 } from "three";
import type { Asset } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { evaluateDrawing } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveThermalAt } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🌡️thermal/🟦️.ts";

const folder = resolve(import.meta.dir, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation");
const rows = [];
for (const item of readdirSync(folder, { withFileTypes: true }).filter(item => item.isDirectory())) {
  const subject = JSON.parse(readFileSync(join(folder, item.name, "🔣️.json"), "utf8")).asset as Asset;
  const clip = subject.clips.find(candidate => candidate.id === "diurnal-transpiration");
  if (clip === undefined) continue;
  const at = (timeS: number) => ({ kind: "clip", clip: clip.id, timeS } as const);
  const from = (p: { x: number; y: number; z: number }) => new Vector3(p.x, p.y, p.z);
  const start = evaluateDrawing(subject, at(0));
  const end = evaluateDrawing(subject, at(clip.durationS));
  const samples = [0, 5, 7, 9, 12, 15, 18, 24].map(t => evaluateDrawing(subject, at(t)));
  const placement = Math.max(...samples.flatMap(sample => subject.rig.bones.map(b => from(start.bones[b.id]!.frame.o).distanceTo(from(sample.bones[b.id]!.frame.o)))));
  const variation = Math.max(...Object.keys(start.thermal.emitters).map(emitter => {
    const strength = samples.map(state => state.thermal.emitters[emitter] ?? 0);
    return Math.max(...strength) - Math.min(...strength);
  }));
  const emitterWrap = Math.max(...Object.keys(start.thermal.emitters).map(emitter => Math.abs((start.thermal.emitters[emitter] ?? 0) - (end.thermal.emitters[emitter] ?? 0))));
  const temperature = [-.02, 0, .02].map(t => solveThermalAt(subject, at(clip.durationS + t)));
  const mid = temperature[1]!;
  const thermalWrapK = Math.max(...Object.keys(mid.regions).map(id => Math.abs(temperature[2]!.regions[id]!.surfaceTempC - temperature[0]!.regions[id]!.surfaceTempC)));
  const absorbed = samples.map(state => Object.values(state.thermal.regions).map(region => region.sunlitFraction));
  rows.push({ id: subject.id, placement, variation, emitterWrap, thermalWrapK, exposureMoves: absorbed.some(frame => frame.some((fraction, i) => fraction !== absorbed[0]![i])) });
}
writeFileSync(join(import.meta.dir, "🗑️generated", "diurnal-motion-probe.json"), JSON.stringify(rows));
console.log(rows.length, "diurnal cycles", { greatestGeometryM: Math.max(...rows.map(r => r.placement)), greatestEmitterWrap: Math.max(...rows.map(r => r.emitterWrap)), greatestThermalSeamK: Math.max(...rows.map(r => r.thermalWrapK)) });
console.log(rows.filter(r => r.variation <= 0 || !r.exposureMoves || r.emitterWrap > 1e-8 || r.thermalWrapK > .15));

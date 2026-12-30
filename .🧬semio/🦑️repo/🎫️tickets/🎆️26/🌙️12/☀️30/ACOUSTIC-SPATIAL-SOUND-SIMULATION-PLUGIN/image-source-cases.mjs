import { mkdir, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { createDefaultScene, simulate } from "../../../../../../../✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/engine.mjs";

import { createSpecularAnalysis } from "../../../../../../../✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/specular-analysis.mjs";

const cases = [
  ["treated-room", [6, 5, 2.7], 0.5],
  ["moderate-room", [10, 8, 3], 0.2],
  ["absorptive-room", [6, 5, 2.7], 0.8],
  ["large-room", [20, 12, 6], 0.2],
  ["asymmetric-octaves", [8, 6, 3.2], null],
];
const axes = ["x", "y", "z"];
const metricKeys = ["clarity50", "clarity80", "directToReverberant", "centreTime"];
const fixtures = cases.map(([name, dimensions, absorption]) => {
  const scene = createDefaultScene();
  const [width, depth, height] = dimensions;
  Object.assign(scene.room, { width, depth, height });
  Object.values(scene.room.boundaries).forEach((band, wall) => {
    for (let octave = 0; octave < band.length; octave += 1) band[octave] = absorption ?? 0.1 + ((wall * 3 + octave * 2) % 8) * 0.1;
  });
  const source = dimensions.map((dimension, axis) => dimension * [0.24, 0.37, 0.31][axis]);
  const listener = dimensions.map((dimension, axis) => dimension * [0.67, 0.51, 0.63][axis]);
  scene.sources[0].position = Object.fromEntries(axes.map((axis, index) => [axis, source[index]]));
  scene.sources[0].power = 1;
  scene.receivers[0].position = Object.fromEntries(axes.map((axis, index) => [axis, listener[index]]));
  const { pairs: [pair], speedOfSound: speed } = simulate(scene);
  const maxOrder = absorption === null ? 18 : 40;
  const request = {scene, sourceId: scene.sources[0].id, receiverId: scene.receivers[0].id, maxOrder};
  const analysis = createSpecularAnalysis(request);
  let progress;
  do { progress = analysis.step(); } while (!progress.result);
  return {
    name, dimensions, absorption, source, listener, speed,
    boundaries: scene.room.boundaries, specular: progress.result,
    paths: [pair.direct, ...pair.reflections].map(({ distance, energy }) => ({ distance, energy })),
    metrics: Object.fromEntries(metricKeys.map((key) => [key, pair[key]])),
  };
});
const output = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated", "image-source-cases.json");
await mkdir(dirname(output), { recursive: true });
await writeFile(output, JSON.stringify(fixtures, null, 2));

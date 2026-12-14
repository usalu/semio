/** Fine timer profile of one asset: bun profile2.ts <asset-id> [clip-limit] */
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { assetPathsFromFiles, readStreamedAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { evaluateDrawing } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveThermalAt, thermalSession } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🌡️thermal/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";
import { frameTimes, modelOf, modelOfAsset, authoredScales } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🟦️.ts";
import { writeFbxViews } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🎬️fbx/🟦️.ts";
import { writeGlbDetailed } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🧊️glb/🟦️.ts";
import { writeModel } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🗿️model/🟦️.ts";
import { producerDigest } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/📦️batch/🔏️producer/🟦️.ts";
import { checkGlb, checkFbx, expectedScenes, contactSurfaces } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/🔍️oracles/🟦️.ts";

const id = process.argv[2]!;
const clipLimit = Number(process.argv[3] ?? 99);
const lap = async <T>(label: string, f: () => Promise<T> | T): Promise<T> => {
  const t = performance.now();
  const r = await f();
  console.log(`${label.padEnd(34)} ${((performance.now() - t) / 1000).toFixed(2)} s`);
  return r;
};
const entry = (await assetPathsFromFiles()).find((e) => e.folder === id)!;
const { asset } = await readStreamedAsset(entry);
console.log(id, "scales", authoredScales(asset.volumes).join(), "poses", asset.poses.length, "clips", asset.clips.map((c) => c.id + ":" + frameTimes(c, undefined).length).join(","), "bones", asset.rig.bones.length);
const SR = fileURLToPath(new URL("../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage", import.meta.url));
const RR = resolve(SR, "../../..");
await lap("producerDigest", () => producerDigest([resolve(SR, "🔨️modules"), resolve(SR, "🧬️schema"), resolve(RR, "🧰️framework/🔨️modules/🧊️3d/🗿️model")], RR));
for (const p of asset.poses.filter((x) => x.key !== true)) await lap("evaluateDrawing pose " + p.id, () => evaluateDrawing(asset, { kind: "pose", pose: p.id }));
const clips = asset.clips.slice(0, clipLimit);
for (const clip of clips) {
  const times = frameTimes(clip, undefined);
  let t = performance.now();
  const states = times.map((timeS) => evaluateDrawing(asset, { kind: "clip", clip: clip.id, timeS }));
  console.log(`clip ${clip.id} evaluate x${times.length}`.padEnd(34), ((performance.now() - t) / 1000).toFixed(2), "s");
  const session = thermalSession();
  t = performance.now();
  if (asset.thermal.emitters !== undefined) times.forEach((timeS) => solveThermalAt(asset, { kind: "clip", clip: clip.id, timeS }, undefined, { session }));
  console.log(`clip ${clip.id} thermal x${times.length}`.padEnd(34), ((performance.now() - t) / 1000).toFixed(2), "s");
  t = performance.now();
  states.forEach((s) => solveStructure(s));
  console.log(`clip ${clip.id} structure x${times.length}`.padEnd(34), ((performance.now() - t) / 1000).toFixed(2), "s");
}
const scale0 = authoredScales(asset.volumes)[0]!;
await lap("modelOfAsset poses all", () => modelOfAsset(asset, { style: "realistic", poses: "all", clips: [] }));
for (const clip of clips.slice(0, 1)) {
  for (const view of ["light-solid", "thermal", "forces"] as const) await lap(`modelOf clip ${view} 1:${scale0}`, () => modelOf(asset, { style: "realistic", scale: scale0, view, at: { kind: "clip", clip: clip.id, timeS: 0 }, poses: [], clips: [clip.id] }));
  await lap("writeFbxViews light-solid", () => writeFbxViews(asset, { style: "realistic", clip: clip.id, scale: scale0, views: ["light-solid"] }));
  await lap("writeModel clip", () => writeModel(asset, { style: "realistic", clip: clip.id }));
}
const pose = asset.poses.find((x) => x.key !== true)!;
const glb = await lap("writeGlbDetailed " + pose.id, () => writeGlbDetailed(asset, { style: "realistic", pose: pose.id }));
await lap("checkGlb", () => checkGlb(glb.bytes, "x.glb", "pose", expectedScenes(asset), contactSurfaces(asset)));
if (clips[0] !== undefined) {
  const fbx = (await writeFbxViews(asset, { style: "realistic", clip: clips[0].id, scale: scale0, views: ["light-solid"] }))[0]!.result;
  await lap("checkFbx", () => checkFbx(fbx.bytes, "clip", { clip: clips[0]!.id, durationS: clips[0]!.durationS, fps: clips[0]!.fps, bones: asset.rig.bones.map((b) => b.id) }));
  await lap("checkFbx again", () => checkFbx(fbx.bytes, "clip", { clip: clips[0]!.id, durationS: clips[0]!.durationS, fps: clips[0]!.fps, bones: asset.rig.bones.map((b) => b.id) }));
}

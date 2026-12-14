/** Where the make side of one asset spends its seconds: bun profile5.ts <asset-id> */
import { assetPathsFromFiles, readStreamedAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { writeFbxViews } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🎬️fbx/🟦️.ts";
import { writeGlbDetailed } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🧊️glb/🟦️.ts";
import { writeModel } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🗿️model/🟦️.ts";
import { modelOf, modelOfAsset, authoredScales } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🟦️.ts";
import { qualityOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/⏱️job/🟦️.ts";
import { tessellate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { encodeFbxDetailed } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/📤️export/🎬️fbx/🟦️.ts";
import { encodeGlb } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/📤️export/🧊️glb/🟦️.ts";
import { featureEdges } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { edgeMaterialOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🟦️.ts";
import { resolveScenes } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🗿️model/🧩️scenes/🟦️.ts";

const id = process.argv[2]!;
const entry = (await assetPathsFromFiles()).find((e) => e.folder === id)!;
const { asset } = await readStreamedAsset(entry);
const clip = asset.clips[0]!;
const scale = authoredScales(asset.volumes)[0]!;
const lap = async <T>(label: string, f: () => Promise<T> | T): Promise<T> => {
  const t = performance.now();
  const c = process.cpuUsage();
  const r = await f();
  const used = process.cpuUsage(c);
  console.log(`${label.padEnd(46)} ${((performance.now() - t) / 1000).toFixed(2)} s wall ${((used.user + used.system) / 1e6).toFixed(2)} s cpu`);
  return r;
};
const phases = (name: string): { progress: (done: number, total: number, label: any) => void; show: () => void } => {
  let last = performance.now();
  let current = "start";
  const acc = new Map<string, number>();
  return {
    progress: (_d, _t, label) => { const now = performance.now(); acc.set(current, (acc.get(current) ?? 0) + now - last); last = now; current = typeof label === "string" ? label : (label?.en ?? "?"); },
    show: () => { const now = performance.now(); acc.set(current, (acc.get(current) ?? 0) + now - last); console.log(`  phases ${name}: ${[...acc].map(([k, v]) => `${k} ${(v / 1000).toFixed(2)}`).join(" | ")}`); },
  };
};
console.log(id, "clip", clip.id, "scale", scale, "bones", asset.rig.bones.length);
const at = { kind: "clip", clip: clip.id, timeS: 0 } as const;
const opt = { style: "realistic", scale, at, poses: [], clips: [clip.id] } as const;
await lap("modelOf thermal clip flowGeometry:true (cold)", () => modelOf(asset, { ...opt, view: "thermal" }));
await lap("modelOf thermal clip flowGeometry:true (warm flow)", () => modelOf(asset, { ...opt, view: "thermal" }));
await lap("modelOf thermal clip flowGeometry:false", () => modelOf(asset, { ...opt, view: "thermal", flowGeometry: false }));
await lap("modelOf thermal no clip flowGeometry:false", () => modelOf(asset, { ...opt, clips: [], view: "thermal", flowGeometry: false }));
await lap("modelOf forces clip", () => modelOf(asset, { ...opt, view: "forces" }));
await lap("modelOf forces no clip", () => modelOf(asset, { ...opt, clips: [], view: "forces" }));
await lap("modelOf light-solid clip", () => modelOf(asset, { ...opt, view: "light-solid" }));
await lap("modelOf light-solid no clip", () => modelOf(asset, { ...opt, clips: [], view: "light-solid" }));
for (const view of ["light-solid", "thermal", "forces"] as const) {
  const procedural = await modelOf(asset, { ...opt, view });
  const resolved = await lap(`  tessellate ${view} 1:${scale}`, () => tessellate(procedural, qualityOf(asset, scale)));
  await lap(`  encodeFbx ${view}`, () => encodeFbxDetailed(resolved, { animation: clip.id, variant: view, format: "binary" }, { report: () => {}, cancelled: () => false }));
}
for (const view of ["light-solid", "thermal", "forces"] as const) {
  const p = phases("fbx " + view);
  await lap(`writeFbxViews ${view} (warm)`, () => writeFbxViews(asset, { style: "realistic", clip: clip.id, scale, views: [view] }, { progress: p.progress }));
  p.show();
}
{
  const p = phases("model clip");
  await lap("writeModel clip", () => writeModel(asset, { style: "realistic", clip: clip.id }, { progress: p.progress }));
  p.show();
}
const pose = asset.poses.find((x) => x.key !== true)!;
{
  const p = phases("glb");
  await lap("writeGlbDetailed pose", () => writeGlbDetailed(asset, { style: "realistic", pose: pose.id }, { progress: p.progress }));
  p.show();
}
const doc = await lap("modelOfAsset pose", () => modelOfAsset(asset, { style: "realistic", at: { kind: "pose", pose: pose.id }, poses: [pose.id], clips: [] }));
const res = await lap("  resolveScenes", () => resolveScenes(doc, (s) => qualityOf(asset, s), { report: () => {}, cancelled: () => false }));
const edged = await lap("  featureEdges shareVertices", () => featureEdges(res, Math.PI / 6, { shareVertices: true, material: edgeMaterialOf(doc) }, { report: () => {}, cancelled: () => false }));
await lap("  encodeGlb", () => encodeGlb(edged, { pose: pose.id, animations: false, variants: true, compact: true }, { report: () => {}, cancelled: () => false }));

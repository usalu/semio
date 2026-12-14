/** Per-kind seconds of the file set of one asset, produced as exportModels does (one asset object, the plan order) and checked as auditFiles does: bun profile4.ts <asset-id> */
import { assetPathsFromFiles, readStreamedAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { writeFbxViews } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🎬️fbx/🟦️.ts";
import { writeGlbDetailed } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🧊️glb/🟦️.ts";
import { plannedFiles, writeModel, type PlannedFile } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🗿️model/🟦️.ts";
import { writeZip } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🗜️zip/🟦️.ts";
import { modeOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🟦️.ts";
import type { View } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🔗️contracts/🟦️.ts";
import { checkFbx, checkGlb, checkModelText, contactSurfaces, expectedScenes } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/🔍️oracles/🟦️.ts";

const id = process.argv[2]!;
const entry = (await assetPathsFromFiles()).find((e) => e.folder === id)!;
const { asset } = await readStreamedAsset(entry);
const views: View[] = ["light-solid", "thermal", "forces"];
const plan = plannedFiles(asset, { style: "realistic", views });
const make = new Map<string, { n: number; s: number; max: number }>();
const check = new Map<string, { n: number; s: number; max: number }>();
const add = (m: Map<string, { n: number; s: number; max: number }>, k: string, s: number): void => { const e = m.get(k) ?? { n: 0, s: 0, max: 0 }; e.n++; e.s += s; e.max = Math.max(e.max, s); m.set(k, e); };
const bytesOf = new Map<string, Uint8Array>();
const bones = asset.rig.bones.map((b) => b.id);
const scenes = expectedScenes(asset);
const outside = contactSurfaces(asset);
const groups = new Map<string, { clip: string; scale: number; views: View[]; names: string[] }>();
for (const p of plan) if (p.kind === "fbx") { const g = groups.get(`${p.item}|${p.scale}|${modeOf(p.view as View)}`) ?? { clip: p.item as string, scale: p.scale!, views: [], names: [] }; g.views.push(p.view as View); g.names.push(p.name); groups.set(`${p.item}|${p.scale}|${modeOf(p.view as View)}`, g); }
let t0 = performance.now();
const total0 = t0;
const lapMake = (kind: string, t: number): void => add(make, kind, (performance.now() - t) / 1000);
for (const g of groups.values()) {
  const t = performance.now();
  const r = await writeFbxViews(asset, { style: "realistic", clip: g.clip, scale: g.scale, views: g.views });
  lapMake(`fbx ${modeOf(g.views[0]!)}`, t);
  for (const { view, result } of r) bytesOf.set(g.names[g.views.indexOf(view)]!, result.bytes);
}
for (const p of plan) {
  if (p.kind === "zip" || p.kind === "fbx") continue;
  const t = performance.now();
  if (p.kind === "glb") bytesOf.set(p.name, (await writeGlbDetailed(asset, { style: "realistic", pose: p.item as never })).bytes);
  else bytesOf.set(p.name, new TextEncoder().encode(await writeModel(asset, { style: "realistic", ...(p.subject === "pose" ? { pose: p.item as never } : { clip: p.item as never }) })));
  lapMake(`${p.kind} ${p.subject}`, t);
}
{ const t = performance.now(); writeZip(plan.filter((p) => p.kind !== "zip").map((p) => ({ name: p.name, bytes: bytesOf.get(p.name)! })), "x"); lapMake("zip", t); }
const makeTotal = (performance.now() - total0) / 1000;
const total1 = performance.now();
const lapCheck = (kind: string, t: number): void => add(check, kind, (performance.now() - t) / 1000);
for (const p of plan) {
  if (p.kind === "zip") continue;
  const bytes = bytesOf.get(p.name)!;
  const t = performance.now();
  if (p.kind === "glb") await checkGlb(bytes, p.name, "x", scenes, outside);
  else if (p.kind === "fbx") { const clip = asset.clips.find((c) => c.id === p.item)!; await checkFbx(bytes, "x", { clip: clip.id, durationS: clip.durationS, fps: clip.fps, bones }); }
  else checkModelText(new TextDecoder().decode(bytes), "x", bones, p.subject === "clip" ? (p.item as string) : undefined, scenes);
  lapCheck(`${p.kind} ${p.subject}`, t);
}
const show = (title: string, m: Map<string, { n: number; s: number; max: number }>, total: number): void => { console.log(`${title} total ${total.toFixed(1)} s`); for (const [k, e] of m) console.log(`  ${k.padEnd(14)} x${String(e.n).padEnd(3)} ${e.s.toFixed(1).padStart(6)} s  max ${e.max.toFixed(2)} s  MB ${(plan.filter((p) => `${p.kind} ${p.subject}` === k).reduce((n, p) => n + (bytesOf.get(p.name)?.length ?? 0), 0) / 1048576).toFixed(1)}`); };
show("make", make, makeTotal);
show("check", check, (performance.now() - total1) / 1000);

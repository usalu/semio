/** 🦴 Retro study sheet of one or more assets: rest frames of every bone and, per scale the asset draws, the realistic bounding boxes (2D per view in the default pose, 3D at rest) as the proportions to draw within (never geometry to copy).
 *
 * Run: <bun> rest.ts <category/slug> … → `../🗑️generated/retro/rest/<slug>.json`
 */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const S = resolve(HERE, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { restFrames } = await load("🔨️modules/🦴️rig/🟦️.ts");
const { restBounds } = await load("🔨️modules/🧊️volume/📦️bounds/🟦️.ts");
const out = join(HERE, "..", "🗑️generated", "retro", "rest");
mkdirSync(out, { recursive: true });
const r = (v: number): number => Math.round(v * 1e4) / 1e4;
for (const slug of process.argv.slice(2)) {
  const asset = JSON.parse(readFileSync(join(S, "🗂️catalog", slug, "🔣️.json"), "utf8")).asset;
  const frames = restFrames(asset.rig);
  const rest = Object.fromEntries(asset.rig.bones.map((bone: any) => [bone.id, { o: frames[bone.id].frame.o, u: frames[bone.id].frame.u, v: frames[bone.id].frame.v, w: frames[bone.id].frame.w, length: bone.lengthM, parent: bone.parent ?? null }]));
  const scales: Record<string, unknown> = {};
  for (const scale of ["50", "100", "200", "500"]) {
    const representation = asset.representations[scale];
    if (representation?.status !== "authored") continue;
    const denominator = Number(scale);
    const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator } });
    const boxes: Record<string, number[]> = {};
    for (const view of ["elevation", "front", "plan"]) {
      const pts = state.shapes[view].filter((e: any) => e.shape.role !== "ground").flatMap((e: any) => e.rings.flat());
      boxes[view] = [r(Math.min(...pts.map((p: any) => p.x))), r(Math.max(...pts.map((p: any) => p.x))), r(Math.min(...pts.map((p: any) => p.y))), r(Math.max(...pts.map((p: any) => p.y)))];
    }
    const volume = asset.volumes?.[scale];
    const bounds = volume?.status === "authored" ? restBounds(asset, volume.body, denominator) : null;
    scales[scale] = { validRange: representation.validRange, boxes, bounds3: bounds === null ? null : { min: bounds.min.map(r), max: bounds.max.map(r) }, bones: [...new Set(Object.values(representation.geometry).flatMap((shapes: any) => shapes.map((s: any) => s.bone)))].sort() };
  }
  writeFileSync(join(out, `${asset.id}.json`), JSON.stringify({ id: asset.id, folder: slug, defaultPose: asset.presentation.defaultPose, materials: asset.materials.map((m: any) => m.id), poses: asset.poses.map((p: any) => p.id), clips: asset.clips.map((c: any) => [c.id, c.durationS]), rest, scales }));
  console.log(asset.id, Object.entries(scales).map(([k, v]: [string, any]) => `${k}: ${JSON.stringify(v.boxes)} 3D ${JSON.stringify(v.bounds3)}`).join("\n  "));
}

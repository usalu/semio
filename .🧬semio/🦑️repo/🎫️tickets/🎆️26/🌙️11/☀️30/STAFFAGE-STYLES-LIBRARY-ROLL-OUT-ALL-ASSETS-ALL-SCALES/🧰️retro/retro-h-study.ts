/** 🏘️ Retro house study aid: the study sheet of `retro-c-study.ts` (rest frames, realistic boxes and solid extents per scale) for several houses in one run.
 *
 * Run: <bun> retro-h-study.ts <slug> … → `../🗑️generated/retro/houses/study-<slug>.json`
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

for (const name of process.argv.slice(2)) {
  const slug = `🏠️houses/${name}`;
  const out = join(HERE, "..", "🗑️generated", "retro", "houses", `study-${name}.json`);
  mkdirSync(dirname(out), { recursive: true });
  const asset = JSON.parse(readFileSync(join(S, "🗂️catalog", slug, "🔣️.json"), "utf8")).asset;
  const r = (v: number): number => Math.round(v * 1e4) / 1e4;
  const frames = restFrames(asset.rig);
  const rest = Object.fromEntries(asset.rig.bones.map((bone: any) => [bone.id, { o: frames[bone.id].frame.o, u: frames[bone.id].frame.u, v: frames[bone.id].frame.v, w: frames[bone.id].frame.w, length: bone.lengthM, parent: bone.parent ?? null }]));
  const resting = structuredClone(asset);
  resting.poses.push({ ...structuredClone(resting.poses[0]), id: "rest-study", bones: {}, ground: undefined, contacts: undefined });
  const scales: Record<string, unknown> = {};
  for (const scale of ["50", "100", "200", "500"]) {
    const denominator = Number(scale);
    if (asset.representations[scale]?.status !== "authored" || asset.volumes?.[scale]?.status !== "authored") continue;
    const boxOf = (a: any, pose: string): Record<string, unknown> => {
      const state = evaluate(a, { kind: "pose", pose }, { kind: "scale", scale: { denominator } });
      const views: Record<string, unknown> = {};
      for (const view of ["elevation", "front", "plan"]) {
        const shapes = state.shapes[view].filter((e: any) => e.shape.role !== "ground");
        const pts = shapes.flatMap((e: any) => e.rings.flat());
        views[view] = { box: [r(Math.min(...pts.map((p: any) => p.x))), r(Math.max(...pts.map((p: any) => p.x))), r(Math.min(...pts.map((p: any) => p.y))), r(Math.max(...pts.map((p: any) => p.y)))], shapes: state.shapes[view].map((e: any) => { const q = e.rings.flat(); return [e.shape.id, e.shape.bone, e.shape.role, e.shape.tone, e.shape.region ?? "", q.length === 0 ? [] : [r(Math.min(...q.map((p: any) => p.x))), r(Math.max(...q.map((p: any) => p.x))), r(Math.min(...q.map((p: any) => p.y))), r(Math.max(...q.map((p: any) => p.y)))]]; }) };
      }
      return views;
    };
    const volume = asset.volumes[scale];
    const bounds = restBounds(asset, volume.body, denominator);
    scales[scale] = {
      validRange: asset.representations[scale].validRange,
      decisions: asset.representations[scale].decisions,
      default: boxOf(asset, asset.presentation.defaultPose),
      rest: boxOf(resting, "rest-study"),
      bounds3: bounds === null ? null : [bounds.min.map(r), bounds.max.map(r)],
      solids: volume.body.map((solid: any) => { const b = restBounds(asset, [solid], denominator); return [solid.id, solid.kind, solid.bone, solid.role, solid.material, solid.tone, b === null ? [] : [b.min.map(r), b.max.map(r)], solid.weights ? "w" : ""]; }),
    };
  }
  writeFileSync(out, JSON.stringify({ id: asset.id, defaultPose: asset.presentation.defaultPose, dimensions: asset.dimensions, materials: asset.materials.map((m: any) => m.id), poses: asset.poses.map((p: any) => p.id), clips: asset.clips.map((c: any) => [c.id, c.durationS ?? null]), rest, scales }));
  console.log("studied", asset.id);
}

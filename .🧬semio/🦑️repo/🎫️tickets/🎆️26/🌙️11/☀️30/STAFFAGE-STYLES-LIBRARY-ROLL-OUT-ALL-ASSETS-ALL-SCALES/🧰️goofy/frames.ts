/** 🦴️ Dumps what goofy modelling needs from the real engine for any assets: the rest frame of every bone, the materials, poses and clips, and per preset scale the realistic 2D box of every view (default pose) and the realistic 3D box at rest.
 *
 * Run: `repo capacity run --memory=1500 --cpu=1 -- repo tools exec --light bun -- frames.ts <category/slug>…` writes `../🗑️generated/goofy/frames/<slug>.json`.
 * @see ./board.py — reads these files
 */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const S = resolve(HERE, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(pathToFileURL(join(S, path)).href);
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { restFrames, solveRig } = await load("🔨️modules/🦴️rig/🟦️.ts");
const { restBounds } = await load("🔨️modules/🧊️volume/📦️bounds/🟦️.ts");

const out = join(HERE, "../🗑️generated/goofy/frames");
mkdirSync(out, { recursive: true });
const round = (n: number): number => Math.round(n * 1e5) / 1e5;
for (const slug of process.argv.slice(2)) {
  const asset = JSON.parse(readFileSync(join(S, "🗂️catalog", slug, "🔣️.json"), "utf8")).asset;
  const frames = restFrames(asset.rig);
  const affine = solveRig(asset.rig, {}, { x: 0, y: 0, angleDeg: 0 });
  const real: Record<string, unknown> = {};
  for (const scale of ["50", "100", "200", "500"]) {
    const representation = asset.representations[scale];
    const volume = asset.volumes?.[scale];
    const entry: Record<string, unknown> = { status: representation?.status ?? "missing", volume: volume?.status ?? "missing" };
    if (representation?.status === "authored") {
      const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: Number(scale) } });
      entry.validRange = representation.validRange;
      entry.box2d = Object.fromEntries(["elevation", "front", "plan"].map((view) => {
        const points = state.shapes[view].filter((s: any) => s.shape.role !== "ground").flatMap((s: any) => s.rings.flat());
        return [view, [Math.min(...points.map((p: any) => p.x)), Math.min(...points.map((p: any) => p.y)), Math.max(...points.map((p: any) => p.x)), Math.max(...points.map((p: any) => p.y))].map(round)];
      }));
      entry.shapes = Object.fromEntries(["elevation", "front", "plan"].map((view) => [view, representation.geometry[view].length]));
    }
    if (volume?.status === "authored") {
      const b = restBounds(asset, volume.body, Number(scale));
      entry.box3d = b === null ? null : { min: [...b.min].map(round), max: [...b.max].map(round) };
      entry.solids = volume.body.length;
    }
    real[scale] = entry;
  }
  const id = slug.split("/").pop()!;
  writeFileSync(join(out, `${id}.json`), JSON.stringify({ id: asset.id, slug, category: slug.split("/")[0], dimensions: asset.dimensions, defaultPose: asset.presentation.defaultPose, poses: asset.poses.map((p: any) => p.id), clips: (asset.clips ?? []).map((c: any) => ({ id: c.id, durationS: c.durationS })), materials: asset.materials.map((m: any) => m.id), bones: Object.fromEntries(asset.rig.bones.map((b: any) => [b.id, { parent: b.parent, lengthM: b.lengthM, o: frames[b.id].frame.o, u: frames[b.id].frame.u, v: frames[b.id].frame.v, w: frames[b.id].frame.w, affine: affine[b.id] }])), real }, null, 1));
  console.log(id, JSON.stringify(real));
}

/** 🦴 Rest frames of the bones of assets for the aquarell board (planar affine of the side elevation, 3D frame and length per bone) and the ruler of every authored scale (realistic 2D boxes per view in the default pose, realistic 3D box at rest; a scale whose drawing is unavailable but whose volume is authored has `views: null` and is modelled in 3D only).
 *
 * Run: `repo capacity run --memory=1500 --cpu=1 -- <bun> frames.ts <category/slug> …` writes `../🗑️generated/aquarell/frames/<slug>.json`.
 */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const S = resolve(HERE, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));
const { restFrames, solveRig } = await load("🔨️modules/🦴️rig/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { restBounds } = await load("🔨️modules/🧊️volume/📦️bounds/🟦️.ts");

const out = join(HERE, "../🗑️generated/aquarell/frames");
mkdirSync(out, { recursive: true });
for (const path of process.argv.slice(2)) {
  const asset = JSON.parse(readFileSync(join(S, "🗂️catalog", path, "🔣️.json"), "utf8")).asset;
  const planar = solveRig(asset.rig, {}, { x: 0, y: 0, angleDeg: 0 });
  const spatial = restFrames(asset.rig);
  const bones = Object.fromEntries(asset.rig.bones.map((bone: { id: string; lengthM: number; parent: string | null }) => [bone.id, { affine: planar[bone.id], frame: spatial[bone.id]!.frame, lengthM: bone.lengthM, parent: bone.parent }]));
  const ruler: Record<string, unknown> = {};
  for (const [scale, representation] of Object.entries(asset.representations) as [string, any][]) {
    const denominator = Number(scale);
    const volume = asset.volumes?.[scale];
    const rest = volume?.status === "authored" ? restBounds(asset, volume.body, denominator) : null;
    if (representation.status !== "authored") {
      if (rest !== null) ruler[scale] = { validRange: null, views: null, rest };
      continue;
    }
    const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator } });
    const views: Record<string, number[] | null> = {};
    for (const view of ["elevation", "front", "plan"]) {
      const points = state.shapes[view].filter((shape: any) => shape.shape.role !== "ground").flatMap((shape: any) => shape.rings.flat());
      views[view] = points.length === 0 ? null : [Math.min(...points.map((p: any) => p.x)), Math.min(...points.map((p: any) => p.y)), Math.max(...points.map((p: any) => p.x)), Math.max(...points.map((p: any) => p.y))];
    }
    ruler[scale] = { validRange: representation.validRange, views, rest };
  }
  writeFileSync(join(out, `${asset.id}.json`), JSON.stringify({ asset: asset.id, materials: asset.materials.map((m: { id: string }) => m.id), defaultPose: asset.presentation.defaultPose, bones, ruler }));
  console.log(`${asset.id}: ${asset.rig.bones.length} bones, scales ${Object.keys(ruler).join(", ")}`);
}

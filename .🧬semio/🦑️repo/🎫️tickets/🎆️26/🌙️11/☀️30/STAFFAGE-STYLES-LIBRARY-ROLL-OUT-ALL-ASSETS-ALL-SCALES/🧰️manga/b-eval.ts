/** 🔬️ Study dump of one asset for the manga modeller (worker manga-b): rig, rest frames, default-pose frames, the realistic boxes of every view and scale and the realistic rest bounds of every body.
 *
 * Run: `<bun> b-eval.ts <category>/<slug> …` (writes `../🗑️generated/manga/b-eval/<slug>.json`).
 */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const S = resolve(here, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const { evaluate } = await import(join(S, "🔨️modules/🧮️evaluation/🟦️.ts"));
const { solveRig, restFrames } = await import(join(S, "🔨️modules/🦴️rig/🟦️.ts"));
const { restBounds } = await import(join(S, "🔨️modules/🧊️volume/📦️bounds/🟦️.ts"));
const out = join(here, "../🗑️generated/manga/b-eval");
mkdirSync(out, { recursive: true });
const r = (n: number): number => Math.round(n * 1e5) / 1e5;
const VIEWS = ["elevation", "front", "plan"] as const;

for (const path of process.argv.slice(2)) {
  const slug = path.split("/")[1]!;
  const asset = JSON.parse(readFileSync(join(S, "🗂️catalog", path, "🔣️.json"), "utf8")).asset;
  const rest = { ...asset, poses: [...asset.poses, { ...asset.poses[0], id: "zero-rest", bones: {}, root: { x: 0, y: 0, angleDeg: 0 }, loads: [], ground: undefined, contacts: undefined }] };
  const result: Record<string, unknown> = { slug, root: asset.rig.root, defaultPose: asset.presentation.defaultPose, materials: asset.materials.map((m: { id: string }) => m.id), bones: asset.rig.bones.map((b: Record<string, unknown>) => ({ id: b.id, parent: b.parent, lengthM: b.lengthM })) };
  result.affines = solveRig(asset.rig, {}, { x: 0, y: 0, angleDeg: 0 });
  result.frames = Object.fromEntries(Object.entries(restFrames(asset.rig)).map(([id, f]) => [id, (f as { frame: unknown }).frame]));
  const scales: Record<string, unknown> = {};
  for (const key of ["50", "100", "200", "500"]) {
    const denominator = Number(key);
    const selector = { kind: "scale", scale: { denominator } };
    const states = { rest: evaluate(rest, { kind: "pose", pose: "zero-rest" }, selector), pose: evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, selector) };
    const entry: Record<string, unknown> = { validRange: asset.representations[key].validRange };
    for (const [name, state] of Object.entries(states)) {
      entry[name] = {
        bones: Object.fromEntries(Object.entries(state.bones).map(([id, b]: [string, any]) => [id, { frame: b.frame, origin: b.origin, tip: b.tip }])),
        views: Object.fromEntries(VIEWS.map((view) => [view, state.shapes[view].map((e: any) => ({ id: e.shape.id, bone: e.shape.bone, role: e.shape.role, z: e.shape.z, filled: e.shape.filled, tone: e.shape.tone, kind: e.shape.kind, closed: e.closed, rings: e.rings.map((ring: any) => ring.map((p: any) => [r(p.x), r(p.y)])) }))])),
      };
    }
    entry.bounds = restBounds(asset, asset.volumes[key].body, denominator);
    entry.solids = asset.volumes[key].body.map((s: any) => ({ id: s.id, kind: s.kind, bone: s.bone, material: s.material, role: s.role, bounds: restBounds(asset, [s], denominator) }));
    scales[key] = entry;
  }
  result.scales = scales;
  writeFileSync(join(out, `${slug}.json`), JSON.stringify(result));
  console.log(slug, "ok");
}

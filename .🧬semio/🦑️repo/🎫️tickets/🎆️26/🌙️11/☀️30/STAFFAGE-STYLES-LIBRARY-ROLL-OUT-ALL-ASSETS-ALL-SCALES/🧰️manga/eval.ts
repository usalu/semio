/** 🖋️ Rig and envelope facts of one asset for the manga sheets: rest affines and frames of every bone, the ground lift per scale, and per authored scale the realistic boxes of the three views (default pose and rest) and of the 3D body at rest.
 *
 * Run: `<bun> eval.ts <category>/<slug> …` (writes `T2/🗑️generated/manga/eval/<slug>.json`, an input cache of `author.py`).
 * @see ./author.py
 */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const S = resolve(here, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const { evaluate } = await import(join(S, "🔨️modules/🧮️evaluation/🟦️.ts"));
const { solveRig, restFrames } = await import(join(S, "🔨️modules/🦴️rig/🟦️.ts"));
const { restBounds } = await import(join(S, "🔨️modules/🧊️volume/📦️bounds/🟦️.ts"));
const VIEWS = ["elevation", "front", "plan"] as const;
const round = (n: number): number => Math.round(n * 1e5) / 1e5;
const out = join(here, "../🗑️generated/manga/eval");
mkdirSync(out, { recursive: true });

for (const path of process.argv.slice(2)) {
  const slug = path.split("/")[1]!;
  const asset = JSON.parse(readFileSync(join(S, "🗂️catalog", path, "🔣️.json"), "utf8")).asset;
  const zero = { ...asset, poses: [...asset.poses, { ...asset.poses[0], id: "zero-rest", bones: {}, root: { x: 0, y: 0, angleDeg: 0 }, loads: [] }] };
  const affines = solveRig(asset.rig, {}, { x: 0, y: 0, angleDeg: 0 });
  const result: Record<string, unknown> = { slug, category: path.split("/")[0], defaultPose: asset.presentation.defaultPose, poses: asset.poses.map((p: { id: string }) => p.id), clips: asset.clips.map((c: { id: string }) => c.id), materials: asset.materials.map((m: { id: string }) => m.id), affines, frames: Object.fromEntries(Object.entries(restFrames(asset.rig)).map(([id, f]) => [id, (f as { frame: unknown }).frame])), bones: asset.rig.bones.map((b: { id: string; parent: string | null; lengthM: number }) => ({ id: b.id, parent: b.parent, lengthM: b.lengthM })) };
  const scales: Record<string, unknown> = {};
  for (const key of ["50", "100", "200", "500"]) {
    const denominator = Number(key);
    const representation = asset.representations[key];
    const volume = asset.volumes?.[key];
    const entry: Record<string, unknown> = { representation: representation?.status ?? "missing", volume: volume?.status ?? "missing" };
    if (representation?.status === "authored") {
      entry.validRange = representation.validRange;
      entry.pens = representation.pens;
      const selector = { kind: "scale", scale: { denominator } };
      const box = (state: { shapes: Record<string, { shape: { role: string }; rings: { x: number; y: number }[][] }[]> }) => Object.fromEntries(VIEWS.map((view) => {
        const points = state.shapes[view]!.filter((s) => s.shape.role !== "ground").flatMap((s) => s.rings.flat());
        return [view, [Math.min(...points.map((p) => p.x)), Math.min(...points.map((p) => p.y)), Math.max(...points.map((p) => p.x)), Math.max(...points.map((p) => p.y))].map(round)];
      }));
      const grounded = evaluate(zero, { kind: "pose", pose: "zero-rest" }, selector);
      entry.lift = [round(grounded.bones[asset.rig.root].origin.x - affines[asset.rig.root]![4]!), round(grounded.bones[asset.rig.root].origin.y - affines[asset.rig.root]![5]!)];
      entry.boxRest = box(grounded);
      entry.boxDefault = box(evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, selector));
      entry.bones2d = [...new Set(VIEWS.flatMap((view) => representation.geometry[view].map((s: { bone: string }) => s.bone)))].sort();
      entry.shapes = Object.fromEntries(VIEWS.map((view) => [view, representation.geometry[view].length]));
    }
    if (volume?.status === "authored") {
      const b = restBounds(asset, volume.body, denominator);
      entry.body = { min: b.min.map(round), max: b.max.map(round), solids: volume.body.length, bones: [...new Set(volume.body.map((s: { bone: string }) => s.bone))].sort() };
    }
    scales[key] = entry;
  }
  result.scales = scales;
  writeFileSync(join(out, `${slug}.json`), JSON.stringify(result));
  console.log(slug, JSON.stringify(scales, null, 0));
}

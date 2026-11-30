/** 🖋️ Evaluates the six approval assets with the real staffage evaluator, realistic and (when the rendition exists) in the manga rendition, at rest and in every pose, and writes rest affines, frames and view rings for the manga preview painter.
 *
 * Run: `node --experimental-transform-types 🧰️manga-eval.ts` (writes `🗑️generated/manga-eval/<slug>.json`).
 */
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const S = join(here, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const { evaluate } = await import(join(S, "🔨️modules/🧮️evaluation/🟦️.ts"));
const { solveRig, restFrames } = await import(join(S, "🔨️modules/🦴️rig/🟦️.ts"));
const ASSETS = ["👤️humans/standing-adult", "🌳️vegetation/apple-tree", "🐕️animals/domestic-cat", "🛋️furniture/cafe-chair", "🚜️vehicles/city-car", "🪑️objects/street-lamp"];
const VIEWS = ["elevation", "front", "plan"] as const;
const round = (n: number): number => Math.round(n * 1e5) / 1e5;
const out = join(here, "🗑️generated/manga-eval");
mkdirSync(out, { recursive: true });
const only = process.argv.slice(2);

for (const path of ASSETS) {
  const slug = path.split("/")[1]!;
  if (only.length > 0 && !only.includes(slug)) continue;
  const asset = JSON.parse(readFileSync(join(S, "🗂️catalog", path, "🔣️.json"), "utf8")).asset;
  const renditionPath = join(S, "🗂️catalog", path, "🎭️styles/manga/🔣️.json");
  const variants: Record<string, unknown> = { realistic: asset };
  if (existsSync(renditionPath)) {
    const rendition = JSON.parse(readFileSync(renditionPath, "utf8")).rendition;
    const strip = (shapes: readonly Record<string, unknown>[]) => shapes.map(({ swatch: _swatch, ...shape }) => shape);
    const geometry = rendition.representations["50"].geometry;
    variants.manga = { ...asset, representations: { ...asset.representations, "50": { ...asset.representations["50"], hatches: [], geometry: { elevation: strip(geometry.elevation), front: strip(geometry.front), plan: strip(geometry.plan) } } } };
    variants.mangaShapes = geometry;
  }
  const poses = ["", ...asset.poses.map((pose: { id: string }) => pose.id)];
  const result: Record<string, unknown> = { slug, poses, parents: Object.fromEntries(asset.rig.bones.map((b: { id: string; parent: string | null }) => [b.id, b.parent])), affines: solveRig(asset.rig, {}, { x: 0, y: 0, angleDeg: 0 }), frames: Object.fromEntries(Object.entries(restFrames(asset.rig)).map(([id, f]) => [id, (f as { frame: unknown }).frame])), bones: asset.rig.bones.map((b: { id: string; parent: string | null; lengthM: number }) => ({ id: b.id, parent: b.parent, lengthM: b.lengthM })) };
  const grounded = evaluate({ ...asset, poses: [{ ...asset.poses[0], id: "zero-rest", bones: {}, root: { x: 0, y: 0, angleDeg: 0 }, loads: [] }] }, { kind: "pose", pose: "zero-rest" }, { kind: "scale", scale: { denominator: 50 } });
  const rootAffine = (result.affines as Record<string, number[]>)[asset.rig.root]!;
  result.lift = [round(grounded.bones[asset.rig.root].origin.x - rootAffine[4]!), round(grounded.bones[asset.rig.root].origin.y - rootAffine[5]!)];
  for (const variant of ["realistic", "manga"]) {
    const subject = variants[variant] as { poses: { id: string }[] } | undefined;
    if (subject === undefined) continue;
    const perPose: Record<string, unknown> = {};
    for (const pose of poses) {
      const zero = { ...subject, poses: [...subject.poses, { ...subject.poses[0], id: "zero-rest", bones: {}, root: { x: 0, y: 0, angleDeg: 0 }, loads: [] }] };
      const state = pose === "" ? evaluate(zero, { kind: "pose", pose: "zero-rest" }, { kind: "scale", scale: { denominator: 50 } }) : evaluate(subject, { kind: "pose", pose }, { kind: "scale", scale: { denominator: 50 } });
      perPose[pose === "" ? "rest" : pose] = Object.fromEntries(VIEWS.map((view) => [view, state.shapes[view].map((e: { shape: Record<string, unknown>; rings: { x: number; y: number }[][]; closed: boolean }) => ({ id: e.shape.id, bone: e.shape.bone, role: e.shape.role, z: e.shape.z, filled: e.shape.filled, tone: e.shape.tone, region: e.shape.region, kind: e.shape.kind, penMm: e.shape.penMm, closed: e.closed, rings: e.rings.map((ring) => ring.map((p) => [round(p.x), round(p.y)])) }))]));
    }
    result[variant] = perPose;
  }
  writeFileSync(join(out, `${slug}.json`), JSON.stringify(result));
  console.log(slug, Object.keys(result).join(","));
}

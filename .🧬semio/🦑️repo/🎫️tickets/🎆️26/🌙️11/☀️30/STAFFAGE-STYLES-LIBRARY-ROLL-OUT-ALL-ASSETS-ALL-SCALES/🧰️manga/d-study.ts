/** 🔬️ Study dump of one asset for the manga modeller `manga-d` (as `c-study.ts`, but only the scales the asset draws in 2D): rig (rest and default-pose frames), and per scale the realistic shapes (bone, role, box in the default pose), the realistic body solids (bone, box at rest and in the pose) and the boxes the envelope is measured against.
 *
 * Run: `<bun> c-study.ts <category>/<slug> …` (writes `../🗑️generated/manga/c/study-<slug>.json`).
 */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const S = resolve(HERE, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { solveRig, restFrames } = await load("🔨️modules/🦴️rig/🟦️.ts");
const { restBounds } = await load("🔨️modules/🧊️volume/📦️bounds/🟦️.ts");
const out = join(HERE, "../🗑️generated/manga/c");
mkdirSync(out, { recursive: true });
const r = (n: number): number => Math.round(n * 1e4) / 1e4;
const VIEWS = ["elevation", "front", "plan"] as const;

for (const path of process.argv.slice(2)) {
  const slug = path.split("/")[1]!;
  const asset = JSON.parse(readFileSync(join(S, "🗂️catalog", path, "🔣️.json"), "utf8")).asset;
  const rest = { ...asset, poses: [...asset.poses, { ...asset.poses[0], id: "zero-rest", bones: {}, root: { x: 0, y: 0, angleDeg: 0 }, loads: [] }] };
  const result: Record<string, unknown> = { slug, dimensions: asset.dimensions, defaultPose: asset.presentation.defaultPose, materials: asset.materials.map((m: any) => m.id), poses: asset.poses.map((p: any) => p.id), clips: asset.clips.map((c: any) => c.id) };
  result.bones = asset.rig.bones;
  result.affines = solveRig(asset.rig, {}, { x: 0, y: 0, angleDeg: 0 });
  result.frames = Object.fromEntries(Object.entries(restFrames(asset.rig)).map(([id, f]) => [id, (f as any).frame]));
  const scales: Record<string, unknown> = {};
  for (const d of [50, 100, 200, 500].filter((d) => asset.representations[String(d)]?.status === "authored")) {
    const selector = { kind: "scale", scale: { denominator: d } };
    const grounded = evaluate(rest, { kind: "pose", pose: "zero-rest" }, selector);
    const posed = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, selector);
    const rootAffine = (result.affines as any)[asset.rig.root];
    const frameOf = (state: any) => Object.fromEntries(Object.entries(state.bones).map(([id, b]: [string, any]) => [id, { o: [r(b.frame.o.x ?? b.frame.o[0]), r(b.frame.o.y ?? b.frame.o[1]), r(b.frame.o.z ?? b.frame.o[2])], u: b.frame.u, v: b.frame.v, w: b.frame.w, tip: b.tip }]));
    const shapesOf = (state: any) => Object.fromEntries(VIEWS.map((view) => [view, state.shapes[view].map((e: any) => {
      const pts = e.rings.flat();
      return { id: e.shape.id, bone: e.shape.bone, kind: e.shape.kind, role: e.shape.role, z: e.shape.z, tone: e.shape.tone, solid: e.shape.solid?.kind, box: pts.length === 0 ? null : [r(Math.min(...pts.map((p: any) => p.x))), r(Math.min(...pts.map((p: any) => p.y))), r(Math.max(...pts.map((p: any) => p.x))), r(Math.max(...pts.map((p: any) => p.y)))] };
    })]));
    const boxOf = (list: any[]) => { const b = list.filter((s) => s.role !== "ground" && s.box).map((s) => s.box); return [Math.min(...b.map((x) => x[0])), Math.min(...b.map((x) => x[1])), Math.max(...b.map((x) => x[2])), Math.max(...b.map((x) => x[3]))]; };
    const posedShapes = shapesOf(posed), restShapes = shapesOf(grounded);
    const volume = asset.volumes[String(d)];
    scales[d] = {
      lift: [r(grounded.bones[asset.rig.root].origin.x - rootAffine[4]), r(grounded.bones[asset.rig.root].origin.y - rootAffine[5])],
      validRange: asset.representations[String(d)].validRange,
      posedFrames: frameOf(posed), restFrames: frameOf(grounded),
      shapes: posedShapes,
      boxes: Object.fromEntries(VIEWS.map((v) => [v, boxOf(posedShapes[v])])),
      restBoxes: Object.fromEntries(VIEWS.map((v) => [v, boxOf(restShapes[v])])),
      bodyRest: restBounds(asset, volume.body, d),
      solids: volume.body.map((s: any) => ({ id: s.id, bone: s.bone, kind: s.kind, role: s.role, material: s.material, tone: s.tone, weights: s.weights, box: restBounds(asset, [s], d) })),
      decisions: asset.representations[String(d)].decisions,
    };
  }
  result.scales = scales;
  writeFileSync(join(out, `study-${slug}.json`), JSON.stringify(result));
  console.log(slug, "ok");
}

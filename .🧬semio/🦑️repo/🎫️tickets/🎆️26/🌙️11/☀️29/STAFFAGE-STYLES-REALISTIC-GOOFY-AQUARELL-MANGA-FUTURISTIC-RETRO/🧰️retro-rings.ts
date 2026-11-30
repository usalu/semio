/** 📻 Retro modelling aid: dumps the rest frames of the approval assets (`rest <out.json>`) or the evaluated rings in world metres of an asset at a pose, of its realistic 1:50 drawing or of the retro rendition laid over it (`rings <category/slug> <pose|-> <realistic|retro> <out.json>`).
 *
 * Run: node --experimental-transform-types --no-warnings 🧰️retro-rings.ts …
 */
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { evaluateDrawing } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { depthOrder } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🧊️depth/🟦️.ts";
import { restFrames } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";

const CATALOG = new URL("../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/", import.meta.url);
const ASSETS = ["👤️humans/standing-adult", "🌳️vegetation/apple-tree", "🐕️animals/domestic-cat", "🛋️furniture/cafe-chair", "🚜️vehicles/city-car", "🪑️objects/street-lamp"];
const load = (slug: string) => JSON.parse(readFileSync(new URL(`${slug}/🔣️.json`, CATALOG), "utf8")).asset;
const [mode, ...rest] = process.argv.slice(2);

if (mode === "rest") {
  const out: Record<string, unknown> = {};
  for (const slug of ASSETS) {
    const asset = load(slug);
    const frames = restFrames(asset.rig);
    out[asset.id] = Object.fromEntries(asset.rig.bones.map((bone: { id: string; lengthM: number }) => [bone.id, { o: frames[bone.id]!.frame.o, u: frames[bone.id]!.frame.u, v: frames[bone.id]!.frame.v, w: frames[bone.id]!.frame.w, length: bone.lengthM }]));
  }
  writeFileSync(rest[0]!, JSON.stringify(out));
} else {
  const [slug, pose, source, out] = rest as [string, string, string, string];
  const asset = load(slug);
  const swatches = new Map<string, string>();
  if (source === "retro") {
    const url = new URL(`${slug}/🎭️styles/retro/🔣️.json`, CATALOG);
    if (!existsSync(url)) throw new Error(`no retro rendition for ${slug}`);
    const geometry = JSON.parse(readFileSync(url, "utf8")).rendition.representations["50"].geometry;
    for (const view of ["elevation", "front", "plan"])
      geometry[view] = geometry[view].map((shape: Record<string, unknown>) => {
        const { swatch, ...plain } = shape;
        swatches.set(`${view} ${shape["id"]}`, swatch as string);
        return plain;
      });
    asset.representations["50"] = { ...asset.representations["50"], geometry, hatches: [] };
    delete asset.representations["50"].sections;
  }
  const state = evaluateDrawing(asset, { kind: "pose", pose: pose === "-" ? asset.presentation.defaultPose : pose }, { kind: "scale", scale: { denominator: 50 } });
  const views: Record<string, unknown> = {};
  for (const view of ["elevation", "front", "plan"] as const) {
    const items = [...state.shapes[view]].map((e, index) => ({ e, index })).sort((a, b) => a.e.shape.z - b.e.shape.z || a.index - b.index).map(({ e }) => e);
    views[view] = depthOrder(state, view, items).map((position) => {
      const e = items[position]!;
      return { id: e.shape.id, bone: e.shape.bone, role: e.shape.role, z: e.shape.z, filled: e.shape.filled, tone: e.shape.tone, penMm: (e.shape as { penMm?: number }).penMm ?? null, swatch: swatches.get(`${view} ${e.shape.id}`) ?? null, closed: e.closed, rings: e.rings.map((ring) => ring.map((p) => [Math.round(p.x * 1e5) / 1e5, Math.round(p.y * 1e5) / 1e5])) };
    });
  }
  writeFileSync(out, JSON.stringify({ asset: asset.id, pose, views }));
}

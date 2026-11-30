/** 🤡 Dumps what the goofy modelling needs from the real evaluator: `frames <out.json>` writes the rest frames of every bone and the realistic 1:50 extents (default pose) of the six approval assets; `rings <category/slug> <pose|-> <rendition.json|-> <out.json>` writes the evaluated world rings (metres, paint order) of the realistic 1:50 drawing or of a rendition laid over the asset.
 *
 * Usage: node 🧰️goofy-rings.ts frames <out.json> | node 🧰️goofy-rings.ts rings <category/slug> <pose|-> <rendition.json|-> <out.json>
 */
import { readFileSync, writeFileSync } from "node:fs";
import { evaluateDrawing } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { depthOrder } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🧊️depth/🟦️.ts";
import { restFrames, solveRig } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";

const CATALOG = new URL("../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/", import.meta.url);
const ASSETS = ["👤️humans/standing-adult", "🌳️vegetation/apple-tree", "🐕️animals/domestic-cat", "🛋️furniture/cafe-chair", "🚜️vehicles/city-car", "🪑️objects/street-lamp"];
const VIEWS = ["elevation", "front", "plan"] as const;
const load = (slug: string) => JSON.parse(readFileSync(new URL(`${slug}/🔣️.json`, CATALOG), "utf8")).asset;
const round = (n: number) => Math.round(n * 1e5) / 1e5;

function ringsOf(asset: any, pose: string, swatches: Map<string, string>) {
  const state = evaluateDrawing(asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator: 50 } } as never);
  const views: Record<string, unknown> = {};
  const boxes: Record<string, number[]> = {};
  for (const view of VIEWS) {
    const items = [...state.shapes[view]].map((e, index) => ({ e, index })).sort((a, b) => a.e.shape.z - b.e.shape.z || a.index - b.index).map(({ e }) => e);
    const box = [Infinity, Infinity, -Infinity, -Infinity];
    views[view] = depthOrder(state, view, items).map((position) => {
      const e = items[position]!;
      if (e.shape.role !== "ground") for (const ring of e.rings) for (const p of ring) { box[0] = Math.min(box[0]!, p.x); box[1] = Math.min(box[1]!, p.y); box[2] = Math.max(box[2]!, p.x); box[3] = Math.max(box[3]!, p.y); }
      return { id: e.shape.id, bone: e.shape.bone, role: e.shape.role, z: e.shape.z, filled: e.shape.filled, tone: e.shape.tone, swatch: swatches.get(`${view} ${e.shape.id}`) ?? null, closed: e.closed, rings: e.rings.map((ring) => ring.map((p) => [round(p.x), round(p.y)])) };
    });
    boxes[view] = box.map(round);
  }
  return { views, boxes };
}

const [mode, ...rest] = process.argv.slice(2);
if (mode === "frames") {
  const out: Record<string, unknown> = {};
  for (const slug of ASSETS) {
    const asset = load(slug);
    const frames = restFrames(asset.rig);
    const affine = solveRig(asset.rig, {}, { x: 0, y: 0, angleDeg: 0 });
    out[asset.id] = {
      slug,
      dimensions: asset.dimensions,
      defaultPose: asset.presentation.defaultPose,
      poses: asset.poses.map((p: any) => p.id),
      bones: Object.fromEntries(asset.rig.bones.map((b: any) => [b.id, { parent: b.parent, lengthM: b.lengthM, o: frames[b.id]!.frame.o, u: frames[b.id]!.frame.u, v: frames[b.id]!.frame.v, w: frames[b.id]!.frame.w, affine: affine[b.id] }])),
      realistic: ringsOf(asset, asset.presentation.defaultPose, new Map()).boxes,
    };
  }
  writeFileSync(rest[0]!, JSON.stringify(out, null, 1));
} else if (mode === "rings") {
  const [slug, pose, renditionPath, out] = rest as [string, string, string, string];
  const asset = load(slug);
  const swatches = new Map<string, string>();
  if (renditionPath !== "-") {
    const geometry = structuredClone(JSON.parse(readFileSync(renditionPath, "utf8")).rendition.representations["50"].geometry);
    for (const view of VIEWS)
      geometry[view] = geometry[view].map((shape: Record<string, unknown>) => {
        const { swatch, ...plain } = shape;
        swatches.set(`${view} ${shape["id"]}`, swatch as string);
        return plain;
      });
    asset.representations["50"] = { ...asset.representations["50"], geometry, hatches: [] };
    delete asset.representations["50"].sections;
  }
  writeFileSync(out, JSON.stringify({ asset: asset.id, pose, ...ringsOf(asset, pose === "-" ? asset.presentation.defaultPose : pose, swatches) }));
} else throw new Error("usage: frames <out.json> | rings <category/slug> <pose|-> <rendition.json|-> <out.json>");

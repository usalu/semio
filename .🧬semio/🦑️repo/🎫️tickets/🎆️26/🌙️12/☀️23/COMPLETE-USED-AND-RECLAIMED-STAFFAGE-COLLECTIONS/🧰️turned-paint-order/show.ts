/** 🔎️ Prints the paint order of one drawing view with the pose depth, the rest depth and the kind of every shape: `bun show.ts <slug> <style> <scale> <pose> <view>`. */
import { drawings, evaluate, files, itemsOf, load } from "./common.ts";

const { shapeDepth, restShapeDepth } = await load("🧮️evaluation/🟦️.ts");
const { depthOrder } = process.env.ORDER ? await import(process.env.ORDER) : await load("🎨️depiction/🧊️depth/🟦️.ts");
const [slug, style, scale, pose, view] = process.argv.slice(2) as [string, string, string, string, any];
const loaded = (await files.loadCatalogFromFiles(files.DEFAULT_CATALOG_ROOT, undefined, new Set([slug]))).loaded[0];
const { styling } = (await drawings(loaded)).find((entry) => entry.id === style)!;
const state = evaluate(loaded.asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator: Number(scale) } }, styling);
const items = itemsOf(state, view);
for (const i of depthOrder(state, view, items)) {
  const s = items[i].shape;
  console.log(s.id, s.bone, s.kind, s.solid?.kind ?? "", s.z, shapeDepth(state, s, view).toFixed(3), restShapeDepth(state.asset, s, view, state.representation).toFixed(3));
}

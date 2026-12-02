/** 🐞️ Lists the drawing items of one view of a manga draft (id, kind, fill, stroke, extent) to see what the depiction makes of the shapes: `<bun> c-debug.ts <category>/<slug> <draft.json> <scale> <view> [id filter] [pose]`. */
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
const HERE = dirname(fileURLToPath(import.meta.url));
const S = join(resolve(HERE, "../../../../../../../.."), "🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { depict, textlessDepictionOptions } = await load("🔨️modules/🎨️depiction/🟦️.ts");
const [path, draft, scale, view, filter, pose] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(join(S, "🗂️catalog", path!, "🔣️.json"), "utf8")).asset;
const style = JSON.parse(readFileSync(join(S, "🗂️catalog/🎭️styles/manga/🔣️.json"), "utf8")).style;
const rendition = JSON.parse(readFileSync(resolve(draft!), "utf8")).rendition;
const state = evaluate(asset, { kind: "pose", pose: pose ?? asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: Number(scale) } }, { style, rendition });
const scene = depict(state, { ...textlessDepictionOptions("manga", "light-solid", Number(scale), view), marginMm: 1.5 });
for (const layer of scene.layers) for (const item of layer.items) {
  if (filter && !String(item.id).includes(filter)) continue;
  const text = JSON.stringify(item);
  console.log(layer.id ?? layer.name, item.id, item.kind, "fill", JSON.stringify(item.fill)?.slice(0, 60), "stroke", JSON.stringify(item.stroke)?.slice(0, 80), text.length, text.slice(0, 260));
}
if (process.env.DEPTH) {
  const { shapeDepth, restShapeDepth } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
  for (const e of state.shapes[view!]) if (process.env.DEPTH.split(",").includes(e.shape.id)) console.log("depth", e.shape.id, e.shape.bone, e.shape.z, "now", shapeDepth(state, e.shape, view), "rest", restShapeDepth(state.asset, e.shape, view, state.representation));
}
if (process.env.CYCLE) {
  const { shapeDepth, restShapeDepth } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
  const [first, second] = process.env.CYCLE.split(",");
  const items = [...state.shapes[view!]].map((e: any, index: number) => ({ e, index })).sort((a, b) => a.e.shape.z - b.e.shape.z || a.index - b.index).map(({ e }) => e);
  const d = items.map((e: any) => ({ now: shapeDepth(state, e.shape, view), then: restShapeDepth(state.asset, e.shape, view, state.representation) }));
  const precedes = (i: number, j: number): boolean => {
    const [lo, hi] = i < j ? [i, j] : [j, i];
    const flip = items[lo].shape.bone !== items[hi].shape.bone && d[lo]!.now - d[hi]!.now > 0.002 && d[lo]!.then - d[hi]!.then <= 0.002;
    return flip ? i === hi : i === lo;
  };
  const a = items.findIndex((e: any) => e.shape.id === first), b = items.findIndex((e: any) => e.shape.id === second);
  console.log(first, "precedes", second, precedes(a, b));
  for (let x = 0; x < items.length; x++) if (x !== a && x !== b && precedes(b, x) && precedes(x, a)) console.log("  between:", items[x].shape.id, items[x].shape.bone, "z", items[x].shape.z, "now", d[x]!.now.toFixed(3), "then", d[x]!.then.toFixed(3));
}

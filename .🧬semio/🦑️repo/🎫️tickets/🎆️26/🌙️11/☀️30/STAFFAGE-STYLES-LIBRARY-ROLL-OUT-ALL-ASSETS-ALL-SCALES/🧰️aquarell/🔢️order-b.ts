/** 🔢️ Prints the paint order of one view of an aquarell rendition in the default pose with the depth of every shape now and at rest: `<bun> 🧰️aquarell/🔢️order-b.ts <slug> <scale> <elevation|front|plan>`. */
import { join, resolve } from "node:path";
const S = resolve(import.meta.dir, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (p: string): Promise<any> => import(join(S, p));
const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { evaluate, shapeDepth, restShapeDepth } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { depthOrder } = await load("🔨️modules/🎨️depiction/🧊️depth/🟦️.ts");
const [slug, scale, view] = process.argv.slice(2);
const l = (await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set([slug]))).loaded[0];
const style = (await loadStyles(DEFAULT_CATALOG_ROOT)).map((e: any) => e.style).find((s: any) => s.id === "aquarell");
const rendition = (await readRendition(l.categoryFolder, l.folder, "aquarell", DEFAULT_CATALOG_ROOT)).rendition;
const state = evaluate(l.asset, { kind: "pose", pose: l.asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: Number(scale) } }, { style, rendition });
const items = state.shapes[view].map((e: any, index: number) => ({ e, index })).sort((a: any, b: any) => a.e.shape.z - b.e.shape.z || a.index - b.index).map((x: any) => x.e);
const order = depthOrder(state, view, items);
console.log(order.map((i: number) => `${items[i].shape.id}(z${items[i].shape.z} now ${items[i].shape.role === "ground" ? "-" : shapeDepth(state, items[i].shape, view).toFixed(3)} then ${items[i].shape.role === "ground" ? "-" : restShapeDepth(state.asset, items[i].shape, view, state.representation).toFixed(3)})`).join("\n"));
const T = 0.002;
const d = items.map((e: any) => (e.shape.role === "ground" ? null : { now: shapeDepth(state, e.shape, view), then: restShapeDepth(state.asset, e.shape, view, state.representation) }));
const after: number[][] = items.map(() => []);
for (let i = 0; i < items.length; i++) for (let j = i + 1; j < items.length; j++) {
  const a = d[i], b = d[j];
  const flip = a !== null && b !== null && items[i].shape.bone !== items[j].shape.bone && a.now - b.now > T && a.then - b.then <= T;
  if (flip) after[j]!.push(i); else after[i]!.push(j);
}
const waiting = items.map(() => 0);
for (const t of after) for (const x of t) waiting[x]!++;
const done = new Set<number>();
while (done.size < items.length) {
  let pick = items.findIndex((_: any, i: number) => !done.has(i) && waiting[i] === 0);
  if (pick < 0) {
    pick = items.findIndex((_: any, i: number) => !done.has(i));
    const blockers = items.map((_: any, i: number) => i).filter((i: number) => !done.has(i) && after[i]!.includes(pick));
    console.log(`CYCLE: forced ${items[pick].shape.id}; still owed before it: ${blockers.map((i: number) => items[i].shape.id).join(", ")}`);
  }
  done.add(pick);
  for (const x of after[pick]!) waiting[x]!--;
}

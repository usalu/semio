/** 🔬️ The covering cells and the paint rank of two shapes over frames of a clip: `bun pair.ts <module> <slug> <style> <clip> <view> <a> <b> <from> <to>`. */
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { drawings, evaluate, files, itemsOf, load } from "./common.ts";

const [module, slug, style, clip, view, first, second, from, to] = process.argv.slice(2) as string[];
const { depthOrder, compare, rasterOf } = await import(pathToFileURL(resolve(module!)).href);
const { shapeFaces } = await load("🧮️evaluation/🟦️.ts");
const loaded = (await files.loadCatalogFromFiles(files.DEFAULT_CATALOG_ROOT, undefined, new Set([slug]))).loaded[0];
const { styling } = (await drawings(loaded)).find((entry) => entry.id === style)!;
for (let frame = Number(from); frame <= Number(to); frame++) {
  const state = evaluate(loaded.asset, { kind: "clip", clip, timeS: frame / 30 }, { kind: "scale", scale: { denominator: 50 } }, styling);
  const items = itemsOf(state, view as any);
  const [i, j] = [first, second].map((id) => items.findIndex((e: any) => e.shape.id === id)) as [number, number];
  const order = depthOrder(state, view, items);
  const r = [i, j].map((k) => rasterOf(shapeFaces(state, items[k].shape, view), view, 0.012));
  console.log(frame, JSON.stringify(compare(r[0], r[1])), order.indexOf(i), order.indexOf(j));
}

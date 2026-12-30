/** 🥊️ Which of two shapes is nearer on how many shared cells, for every pair of the listed shapes of one view in a pose: `bun pairs.ts <opened depth module> <slug> <style> <scale> <pose> <view> <id,id,…>` (the module is a copy of the depth module that also exports `compare` and `rasterOf`). */
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { drawings, evaluate, files, itemsOf, load } from "../🧰️turned-paint-order/common.ts";

const [module, slug, style, scale, pose, view, ids] = process.argv.slice(2) as string[];
const { compare, rasterOf } = await import(pathToFileURL(resolve(module!)).href);
const { shapeFaces } = await load("🧮️evaluation/🟦️.ts");
const loaded = (await files.loadCatalogFromFiles(files.DEFAULT_CATALOG_ROOT, undefined, new Set([slug]))).loaded[0];
const { styling } = (await drawings(loaded)).find((entry) => entry.id === style)!;
const state = evaluate(loaded.asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator: Number(scale) } }, styling);
const items = itemsOf(state, view as any);
const picked = ids!.split(",").map((id) => items.findIndex((e: any) => e.shape.id === id));
const rasters = picked.map((k) => rasterOf(shapeFaces(state, items[k].shape, view), view, 0.009));
for (let i = 0; i < picked.length; i++)
  for (let j = i + 1; j < picked.length; j++) {
    const { shared, first, second } = compare(rasters[i], rasters[j]);
    const clear = Math.abs(first - second) * 3 > first + second;
    console.log(`${items[picked[i]!].shape.id} | ${items[picked[j]!].shape.id}: shared ${shared}, nearer ${first} | ${second}${clear ? " clear" : ""}`);
  }

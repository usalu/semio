/** 🧭️ Paint order of one view of a retro rendition in a pose: prints every shape whose id matches the filter with its rest and posed depth and its place in the product's depth order.
 *
 * Run through `../slot.py`: `bun paint-depth.ts <slug> <scale> <view> <pose> [id filter]`.
 *
 * @see ../style-notes-retro.md
 */
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const S = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));
const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { evaluate, shapeDepth, restShapeDepth } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { depthOrder } = await load("🔨️modules/🎨️depiction/🧊️depth/🟦️.ts");
const [slug, scale, view, pose, filter] = process.argv.slice(2) as [string, string, string, string, string | undefined];
const loaded = (await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set([slug]))).loaded.find((entry: any) => entry.asset.id === slug);
const style = (await loadStyles(DEFAULT_CATALOG_ROOT)).map((entry: any) => entry.style).find((entry: any) => entry.id === "retro");
const rendition = (await readRendition(loaded.categoryFolder, loaded.folder, "retro", DEFAULT_CATALOG_ROOT)).rendition;
const state = evaluate(loaded.asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator: Number(scale) } }, { style, rendition });
const items = [...state.shapes[view]].map((e: any, index: number) => ({ e, index })).sort((a: any, b: any) => a.e.shape.z - b.e.shape.z || a.index - b.index).map(({ e }: any) => e);
const order = depthOrder(state, view, items) as number[];
const place = new Map(order.map((index, position) => [index, position]));
items.forEach((item: any, index: number) => {
  if (filter !== undefined && !new RegExp(filter, "u").test(item.shape.id)) return;
  console.log(`${String(index).padStart(3)} -> ${String(place.get(index)).padStart(3)}  z ${item.shape.z.toFixed(3)}  rest ${restShapeDepth(loaded.asset, item.shape, view, state.representation).toFixed(4)}  now ${shapeDepth(state, item.shape, view).toFixed(4)}  ${item.shape.bone.padEnd(12)} ${item.shape.id}`);
});

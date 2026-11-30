/** 🫧 Dumps the evaluated rings (world metres) of an asset at a pose, either of its realistic 1:50 representation or of a rendition file laid over it, for the aquarell preview and envelope check.
 *
 * Usage: node 🧰️aquarell-rings.ts <category/slug> <pose|-> <rendition.json|-> <out.json>
 */
import { readFileSync, writeFileSync } from "node:fs";
import { evaluateDrawing } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { depthOrder } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🧊️depth/🟦️.ts";

const CATALOG = new URL("../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/", import.meta.url);
const [slug, pose, renditionPath, out] = process.argv.slice(2) as [string, string, string, string];
const document = JSON.parse(readFileSync(new URL(`${slug}/🔣️.json`, CATALOG), "utf8"));
const asset = document.asset;
const swatches = new Map<string, string>();
if (renditionPath !== "-") {
  const rendition = JSON.parse(readFileSync(renditionPath, "utf8")).rendition;
  const geometry = rendition.representations["50"].geometry;
  for (const view of ["elevation", "front", "plan"])
    geometry[view] = geometry[view].map((shape: Record<string, unknown>) => {
      const { swatch, ...rest } = shape;
      swatches.set(`${view} ${shape["id"]}`, swatch as string);
      return rest;
    });
  asset.representations["50"] = { ...asset.representations["50"], geometry, hatches: [], pens: { body: 0.25, detail: 0.13, texture: 0.1, glazing: 0.1, ground: 0.3 } };
  delete asset.representations["50"].sections;
}
const state = evaluateDrawing(asset, { kind: "pose", pose: pose === "-" ? asset.presentation.defaultPose : pose }, { kind: "scale", scale: { denominator: 50 } });
const views: Record<string, unknown> = {};
for (const view of ["elevation", "front", "plan"] as const) {
  const items = [...state.shapes[view]].map((e, index) => ({ e, index })).sort((a, b) => a.e.shape.z - b.e.shape.z || a.index - b.index).map(({ e }) => e);
  views[view] = depthOrder(state, view, items).map((position) => {
    const e = items[position]!;
    return { id: e.shape.id, bone: e.shape.bone, role: e.shape.role, z: e.shape.z, filled: e.shape.filled, tone: e.shape.tone, penMm: e.shape.penMm ?? null, swatch: swatches.get(`${view} ${e.shape.id}`) ?? null, closed: e.closed, rings: e.rings.map((ring) => ring.map((p) => [Math.round(p.x * 1e5) / 1e5, Math.round(p.y * 1e5) / 1e5])) };
  });
}
writeFileSync(out, JSON.stringify({ asset: asset.id, pose: state.query, views }));

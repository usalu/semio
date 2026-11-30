/** 📏 Prints the world extents (metres, default pose) of every filled body shape of the aquarell 2D rendition of one asset per view, the hand modeller's ruler: bun 🧰️aquarell-volumes-extents.ts <category/slug> [role,...] */
import { readFileSync } from "node:fs";
import { evaluateDrawing } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";

const CATALOG = new URL("../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/", import.meta.url);
const [slug, roles = "body"] = process.argv.slice(2) as [string, string | undefined];
const asset = JSON.parse(readFileSync(new URL(`${slug}/🔣️.json`, CATALOG), "utf8")).asset;
const rendition = JSON.parse(readFileSync(new URL(`${slug}/🎭️styles/aquarell/🔣️.json`, CATALOG), "utf8")).rendition;
const geometry = structuredClone(rendition.representations["50"].geometry);
const swatches = new Map<string, string>();
for (const view of ["elevation", "front", "plan"]) geometry[view] = geometry[view].map(({ swatch, ...shape }: Record<string, unknown>) => (swatches.set(`${view} ${shape["id"]}`, swatch as string), shape));
asset.representations["50"] = { ...asset.representations["50"], geometry, hatches: [], pens: { body: 0.25, detail: 0.13, texture: 0.1, glazing: 0.1, ground: 0.3 } };
delete asset.representations["50"].sections;
const state = evaluateDrawing(asset, { kind: "pose", pose: asset.presentation.defaultPose } as never, { kind: "scale", scale: { denominator: 50 } } as never);
for (const view of ["elevation", "front", "plan"] as const) {
  console.log(`-- ${view}`);
  for (const e of state.shapes[view]) {
    if (!roles.split(",").includes(e.shape.role)) continue;
    const points = e.rings.flat();
    const [xs, ys] = [points.map((p) => p.x), points.map((p) => p.y)];
    console.log(`  ${e.shape.id} [${e.shape.bone}] ${swatches.get(`${view} ${e.shape.id}`)} x ${Math.min(...xs).toFixed(2)}..${Math.max(...xs).toFixed(2)} y ${Math.min(...ys).toFixed(2)}..${Math.max(...ys).toFixed(2)}`);
  }
}

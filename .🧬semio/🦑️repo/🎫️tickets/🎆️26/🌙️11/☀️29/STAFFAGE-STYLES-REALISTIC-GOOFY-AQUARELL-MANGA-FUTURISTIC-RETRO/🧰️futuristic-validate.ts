/** ✅️ Futuristic validation: the style document and the six renditions against the style schema (ajv, the third-party oracle) and against `validateStyle` and `validateRendition` of the catalog module, with the envelope deviation of every view: `repo ./🧰️futuristic-validate.ts`. */
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { boxDeviation, validateRendition, validateStyle } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🎭️styles/🟦️.ts";
import { evaluate } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";

const STAFFAGE = new URL("../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/", import.meta.url);
const ASSETS = ["👤️humans/standing-adult", "🌳️vegetation/apple-tree", "🐕️animals/domestic-cat", "🛋️furniture/cafe-chair", "🚜️vehicles/city-car", "🪑️objects/street-lamp"];
const read = (path: string) => JSON.parse(readFileSync(new URL(path, STAFFAGE), "utf8"));
const schema = (path: string) => JSON.parse(readFileSync(new URL(path, STAFFAGE), "utf8").replaceAll('"semio.staffage/v2', '"https://semio.tech/semio.staffage/v2').replaceAll('"$id": "semio.staffage-style/v1"', '"$id": "https://semio.tech/semio.staffage-style/v1"'));
const require = createRequire(new URL("../../../../../../../package.json", import.meta.url));
const Ajv = require("ajv");
const ajv = new (Ajv.default ?? Ajv)({ allErrors: true, strict: false });
ajv.addSchema(schema("🧬️schema/🔣️.json"));
const check = ajv.compile(schema("🧬️schema/🎭️style/🔣️.json"));
let failures = 0;
const report = (label: string, schemaOk: boolean, issues: readonly { code: string; path: string }[], extra = "") => {
  if (!schemaOk || issues.length > 0) failures += 1;
  console.log(label, "· schema", schemaOk ? "ok" : JSON.stringify(check.errors?.slice(0, 6)), "· issues", issues.length === 0 ? "none" : JSON.stringify(issues.map((i) => `${i.code} ${i.path}`)), extra);
};
const box = (asset: any, geometry: any, viewpoint: "elevation" | "front" | "plan", pose: string) => {
  const derived = { ...asset, representations: { ...asset.representations, "50": { ...asset.representations["50"], geometry } } };
  const points = evaluate(derived, { kind: "pose", pose }, { kind: "scale", scale: { denominator: 50 } } as never).shapes[viewpoint].filter((s: any) => s.shape.role !== "ground").flatMap((s: any) => s.rings.flat());
  return { x0: Math.min(...points.map((p: any) => p.x)), x1: Math.max(...points.map((p: any) => p.x)), y0: Math.min(...points.map((p: any) => p.y)), y1: Math.max(...points.map((p: any) => p.y)) };
};
const styleDocument = read("🗂️catalog/🎭️styles/futuristic/🔣️.json");
report("style futuristic", check(styleDocument) as boolean, validateStyle(styleDocument.style, "futuristic"));
const used = new Set<string>();
for (const slug of ASSETS) {
  const document = read(`🗂️catalog/${slug}/🎭️styles/futuristic/🔣️.json`);
  const asset = read(`🗂️catalog/${slug}/🔣️.json`).asset;
  const geometry = document.rendition.representations["50"].geometry;
  for (const view of ["elevation", "front", "plan"] as const) for (const shape of geometry[view]) used.add(shape.swatch);
  const deviations = (["elevation", "front", "plan"] as const).map((v) => `${v} ${(boxDeviation(box(asset, geometry, v, asset.presentation.defaultPose), box(asset, asset.representations["50"].geometry, v, asset.presentation.defaultPose)) * 100).toFixed(1)} %`).join(", ");
  report(slug, check(document) as boolean, validateRendition(asset, styleDocument.style, document.rendition), `· envelope ${deviations}`);
  if (process.argv.includes("--poses")) {
    let worst = 0, where = "";
    for (const pose of asset.poses) for (const v of ["elevation", "front", "plan"] as const) {
      const deviation = boxDeviation(box(asset, geometry, v, pose.id), box(asset, asset.representations["50"].geometry, v, pose.id));
      if (deviation > worst) { worst = deviation; where = `${pose.id}/${v}`; }
    }
    console.log(`  every pose (${asset.poses.length}): worst envelope ${(worst * 100).toFixed(1)} % at ${where}`);
  }
}
const unused = Object.keys(styleDocument.style.swatches).filter((s) => !used.has(s));
console.log("swatches used", [...used].sort().join(", "), "· unused", unused.length === 0 ? "none" : unused.join(", "));
process.exit(failures === 0 ? 0 : 1);

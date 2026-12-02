/** ✅️ Checks futuristic renditions at every scale they carry: style schema (ajv, the third-party oracle), `validateRendition` (bones, swatches, ranges, kernel volume validators, envelope), the 2D envelope of the default pose and of the worst pose, the 3D rest envelope, and the counts: `sh ./🧰️run.sh ./🧰️check.ts [category/slug…] [--poses]`. */
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { boxDeviation, validateRendition } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🎭️styles/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { boundsDeviation, restBounds } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/📦️bounds/🟦️.ts";
import { completed } from "./🧰️pens.ts";

const STAFFAGE = new URL("../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/", import.meta.url);
const APPROVAL = ["👤️humans/standing-adult", "🌳️vegetation/apple-tree", "🐕️animals/domestic-cat", "🛋️furniture/cafe-chair", "🚜️vehicles/city-car", "🪑️objects/street-lamp"];
const named = process.argv.slice(2).filter((a) => !a.startsWith("--"));
const read = (path: string) => JSON.parse(readFileSync(new URL(path, STAFFAGE), "utf8"));
const schema = (path: string) => JSON.parse(readFileSync(new URL(path, STAFFAGE), "utf8").replaceAll('"semio.staffage/v2', '"https://semio.tech/semio.staffage/v2').replaceAll('"$id": "semio.staffage-style/v1"', '"$id": "https://semio.tech/semio.staffage-style/v1"'));
const require = createRequire(new URL("../../../../../../../../package.json", import.meta.url));
const Ajv = require("ajv");
const ajv = new (Ajv.default ?? Ajv)({ allErrors: true, strict: false });
ajv.addSchema(schema("🧬️schema/🔣️.json"));
const check = ajv.compile(schema("🧬️schema/🎭️style/🔣️.json"));
const style = completed(read("🗂️catalog/🎭️styles/futuristic/🔣️.json").style);
const VIEWS = ["elevation", "front", "plan"] as const;
const pct = (n: number) => `${(n * 100).toFixed(1)}%`;
let failures = 0;
for (const folder of named.length > 0 ? named : APPROVAL) {
  const document = read(`🗂️catalog/${folder}/🎭️styles/futuristic/🔣️.json`);
  const asset = read(`🗂️catalog/${folder}/🔣️.json`).asset;
  const schemaOk = check(document) as boolean;
  const issues = validateRendition(asset, style as never, document.rendition);
  if (!schemaOk || issues.length > 0) failures += 1;
  console.log(folder, "· schema", schemaOk ? "ok" : JSON.stringify(check.errors?.slice(0, 4)), "· issues", issues.length === 0 ? "none" : "");
  for (const issue of issues.slice(0, 12)) console.log(`   ✗ ${issue.code} ${issue.path}: ${issue.message.en.slice(0, 220)}`);
  for (const [scale, representation] of Object.entries(document.rendition.representations) as [string, any][]) {
    const denominator = Number(scale);
    const real = asset.representations[scale];
    const box = (geometry: any, v: (typeof VIEWS)[number], pose: string) => {
      const derived = { ...asset, representations: { ...asset.representations, [scale]: { ...real, geometry } } };
      const points = evaluate(derived, { kind: "pose", pose }, { kind: "scale", scale: { denominator } } as never).shapes[v].filter((s: any) => s.shape.role !== "ground").flatMap((s: any) => s.rings.flat());
      return { x0: Math.min(...points.map((p: any) => p.x)), x1: Math.max(...points.map((p: any) => p.x)), y0: Math.min(...points.map((p: any) => p.y)), y1: Math.max(...points.map((p: any) => p.y)) };
    };
    const g = representation.geometry;
    const at = (pose: string) => VIEWS.map((v) => boxDeviation(box(g, v, pose), box(real.geometry, v, pose)));
    const rest = at(asset.presentation.defaultPose);
    let worst = 0, where = "";
    if (process.argv.includes("--poses")) for (const pose of asset.poses) at(pose.id).forEach((d, i) => { if (d > worst) { worst = d; where = `${pose.id}/${VIEWS[i]}`; } });
    const volume = document.rendition.volumes?.[scale];
    const body = volume === undefined ? "no volume" : `solids ${volume.body.length} · 3D rest ${boundsDeviation(restBounds(asset, volume.body, denominator) as never, restBounds(asset, asset.volumes[scale].body, denominator) as never).map(pct).join(" / ")}`;
    console.log(`   1:${scale} shapes ${VIEWS.map((v) => g[v].length).join(" / ")} (real ${VIEWS.map((v) => real.geometry[v].length).join(" / ")}) · 2D envelope ${rest.map(pct).join(" / ")}${where === "" ? "" : ` · worst pose ${pct(worst)} ${where}`} · ${body} (real ${asset.volumes[scale].body.length})`);
  }
}
process.exit(failures === 0 ? 0 : 1);

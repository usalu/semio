/** 🔎 Retro validation: the style document and the six renditions against the style schema (ajv, the third-party oracle) and against `validateStyle` and `validateRendition` of the catalog module.
 *
 * Run: node --experimental-transform-types --no-warnings 🧰️retro-validate.ts
 */
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { validateRendition, validateStyle } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🎭️styles/🟦️.ts";

const STAFFAGE = new URL("../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/", import.meta.url);
const ASSETS = ["👤️humans/standing-adult", "🌳️vegetation/apple-tree", "🐕️animals/domestic-cat", "🛋️furniture/cafe-chair", "🚜️vehicles/city-car", "🪑️objects/street-lamp"];
const read = (path: string) => JSON.parse(readFileSync(new URL(path, STAFFAGE), "utf8"));
const schema = (path: string) => JSON.parse(readFileSync(new URL(path, STAFFAGE), "utf8").replaceAll('"semio.staffage/v2', '"https://semio.tech/semio.staffage/v2').replaceAll('"semio.staffage-style/v1"', '"https://semio.tech/semio.staffage-style/v1"').replace('"const": "https://semio.tech/semio.staffage-style/v1"', '"const": "semio.staffage-style/v1"').replace('"const": "https://semio.tech/semio.staffage-style/v1"', '"const": "semio.staffage-style/v1"'));
const require = createRequire(new URL("../../../../../../../package.json", import.meta.url));
const Ajv = require("ajv");
const ajv = new (Ajv.default ?? Ajv)({ allErrors: true, strict: false });
ajv.addSchema(schema("🧬️schema/🔣️.json"));
const check = ajv.compile(schema("🧬️schema/🎭️style/🔣️.json"));
let failures = 0;
const report = (label: string, schemaOk: boolean, issues: readonly { code: string; path: string }[]) => {
  if (!schemaOk || issues.length > 0) failures++;
  console.log(label, "schema", schemaOk ? "ok" : JSON.stringify(check.errors?.slice(0, 6)), "issues", issues.length === 0 ? "none" : JSON.stringify(issues.map((i) => `${i.code} ${i.path}`)));
};
const styleDocument = read("🗂️catalog/🎭️styles/retro/🔣️.json");
report("style retro", check(styleDocument) as boolean, validateStyle(styleDocument.style, "retro"));
for (const slug of ASSETS) {
  const document = read(`🗂️catalog/${slug}/🎭️styles/retro/🔣️.json`);
  report(slug, check(document) as boolean, validateRendition(read(`🗂️catalog/${slug}/🔣️.json`).asset, styleDocument.style, document.rendition));
}
process.exit(failures === 0 ? 0 : 1);

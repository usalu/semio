/** 🧾 Retro-b schema check: the retro rendition files of the named assets against the style schema with ajv (the third-party oracle).
 *
 * Run: <bun> retro-b-schema.ts <category/slug> [<category/slug> …]
 */
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";

const STAFFAGE = new URL("../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/", import.meta.url);
const schema = (path: string) => JSON.parse(readFileSync(new URL(path, STAFFAGE), "utf8").replaceAll('"semio.staffage/v2', '"https://semio.tech/semio.staffage/v2').replaceAll('"semio.staffage-style/v1"', '"https://semio.tech/semio.staffage-style/v1"').replaceAll('"const": "https://semio.tech/semio.staffage-style/v1"', '"const": "semio.staffage-style/v1"'));
const require = createRequire(new URL("../../../../../../../../package.json", import.meta.url));
const Ajv = require("ajv");
const ajv = new (Ajv.default ?? Ajv)({ allErrors: true, strict: false });
ajv.addSchema(schema("🧬️schema/🔣️.json"));
const check = ajv.compile(schema("🧬️schema/🎭️style/🔣️.json"));
let failures = 0;
for (const slug of process.argv.slice(2)) {
  const ok = check(JSON.parse(readFileSync(new URL(`🗂️catalog/${slug}/🎭️styles/retro/🔣️.json`, STAFFAGE), "utf8"))) as boolean;
  if (!ok) failures++;
  console.log(slug, "schema", ok ? "ok" : JSON.stringify(check.errors?.slice(0, 4)));
}
process.exit(failures === 0 ? 0 : 1);

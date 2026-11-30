/** 🧾 Validates the aquarell style document and its six renditions against `🧬️schema/🎭️style/🔣️.json` with ajv (third-party check of the handcrafted files): repo ./🧰️aquarell-schema.ts */
import { readFileSync } from "node:fs";
import Ajv from "ajv";

const S = new URL("../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/", import.meta.url);
const read = (path: string): any => JSON.parse(readFileSync(new URL(path, S), "utf8"));
const ajv = new Ajv({ strict: false, allErrors: true });
const style = read("🧬️schema/🎭️style/🔣️.json");
const main = read("🧬️schema/🔣️.json");
ajv.addSchema(main);
ajv.addSchema({ ...main, $id: undefined }, "/semio.staffage/v2");
ajv.addSchema(style);
const validators = [ajv.compile({ $ref: `${style.$id}#/$defs/StyleDocument` }), ajv.compile({ $ref: `${style.$id}#/$defs/RenditionDocument` })];
const files = ["🗂️catalog/🎭️styles/aquarell/🔣️.json", ...["👤️humans/standing-adult", "🌳️vegetation/apple-tree", "🐕️animals/domestic-cat", "🛋️furniture/cafe-chair", "🚜️vehicles/city-car", "🪑️objects/street-lamp"].map((asset) => `🗂️catalog/${asset}/🎭️styles/aquarell/🔣️.json`)];
let failed = 0;
for (const [index, file] of files.entries()) {
  const validate = validators[index === 0 ? 0 : 1]!;
  const ok = validate(read(file));
  if (!ok) failed++;
  console.log(`${ok ? "valid  " : "INVALID"} ${file}${ok ? "" : ` ${JSON.stringify(validate.errors?.slice(0, 4))}`}`);
}
process.exit(failed === 0 ? 0 : 1);

/** 🧾 Validates aquarell renditions against `🧬️schema/🎭️style/🔣️.json` with ajv, a third-party check of the handcrafted files.
 *
 * Run: `repo capacity run --memory=1500 --cpu=1 -- <bun> schema.ts <category/slug> …`; exit code 1 when a file is invalid.
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import Ajv from "ajv";
import { S } from "./common.ts";

const read = (path: string): any => JSON.parse(readFileSync(join(S, path), "utf8"));
const ajv = new Ajv({ strict: false, allErrors: true });
const style = read("🧬️schema/🎭️style/🔣️.json");
const main = read("🧬️schema/🔣️.json");
ajv.addSchema(main);
ajv.addSchema({ ...main, $id: undefined }, "/semio.staffage/v2");
ajv.addSchema(style);
const validate = ajv.compile({ $ref: `${style.$id}#/$defs/RenditionDocument` });
let failed = 0;
for (const asset of process.argv.slice(2)) {
  const ok = validate(read(`🗂️catalog/${asset}/🎭️styles/aquarell/🔣️.json`));
  if (!ok) failed++;
  console.log(`${ok ? "valid  " : "INVALID"} ${asset}${ok ? "" : ` ${JSON.stringify(validate.errors?.slice(0, 4))}`}`);
}
process.exit(failed === 0 ? 0 : 1);

/** 🧾 Checks the aquarell rendition documents of the houses given against the staffage style schema with Ajv (`RenditionDocument`), as `🧰️check-schema.ts` does for the manifest entries. Run: `<bun> h-schema.ts <slug> …`; nothing is written. */
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const staffage = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const json = (path: string) => JSON.parse(readFileSync(join(staffage, path), "utf8"));
const main = json("🧬️schema/🔣️.json"), style = json("🧬️schema/🎭️style/🔣️.json");
const ajv = new Ajv({ strict: false, allErrors: true });
ajv.addSchema(main);
ajv.addSchema({ ...main, $id: undefined }, "/semio.staffage/v2");
ajv.addSchema(style);
const check = ajv.compile({ $ref: style.$id + "#/$defs/RenditionDocument" });
let invalid = 0;
for (const slug of process.argv.slice(2)) {
  const ok = check(json(join("🗂️catalog", "🏠️houses", slug, "🎭️styles", "aquarell", "🔣️.json")));
  if (!ok) invalid += 1;
  console.log(`schema ${slug}: ${ok ? "valid" : JSON.stringify(check.errors?.slice(0, 4))}`);
}
process.exit(invalid === 0 ? 0 : 1);

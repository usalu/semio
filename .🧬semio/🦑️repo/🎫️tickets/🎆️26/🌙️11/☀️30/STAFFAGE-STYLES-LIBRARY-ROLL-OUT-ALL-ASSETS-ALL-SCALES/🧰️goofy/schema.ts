/** 📜️ Judges goofy rendition files against the style schema with ajv (the third-party oracle): `<bun> schema.ts <category/slug>…`; prints one line per file and exits 1 on a violation.
 * @see ./look.ts — the semantic checks (`validateRendition`, envelopes, silhouettes)
 */
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const ROOT = resolve(HERE, "../../../../../../../..");
const S = join(ROOT, "🎓️teaching/🏛️architecture/🧍️staffage");
const schema = (path: string): unknown => JSON.parse(readFileSync(join(S, path), "utf8").replaceAll('"semio.staffage/v2', '"https://semio.tech/semio.staffage/v2').replaceAll('"$id": "semio.staffage-style"', '"$id": "https://semio.tech/semio.staffage-style"'));
const Ajv = createRequire(join(ROOT, "package.json"))("ajv");
const ajv = new (Ajv.default ?? Ajv)({ allErrors: true, strict: false });
ajv.addSchema(schema("🧬️schema/🔣️.json"));
const check = ajv.compile(schema("🧬️schema/🎭️style/🔣️.json"));
let failed = 0;
for (const slug of process.argv.slice(2)) {
  const ok = check(JSON.parse(readFileSync(join(S, "🗂️catalog", slug, "🎭️styles/goofy/🔣️.json"), "utf8"))) as boolean;
  if (!ok) failed++;
  console.log(slug, ok ? "schema ok" : `schema: ${JSON.stringify(check.errors?.slice(0, 5))}`);
}
process.exit(failed === 0 ? 0 : 1);

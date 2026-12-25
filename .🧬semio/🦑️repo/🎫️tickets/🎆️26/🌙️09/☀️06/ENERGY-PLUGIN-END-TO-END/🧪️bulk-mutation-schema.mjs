/** 🧪️ Third-party check: every `bulk` mutation fixture validates against its payload schema (Ajv). */
import { readFileSync, readdirSync } from "node:fs";
import Ajv from "ajv";

const any = new URL("../../../../../../../✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/", import.meta.url);
const read = (url) => JSON.parse(readFileSync(url, "utf8"));
let failures = 0;
let count = 0;
for (const leaf of ["🧾️apply-batch", "🗺️apply-arrangement"]) {
  const validate = new Ajv({ strict: false }).compile(read(new URL(`${encodeURI(`🧬️schema/🧬️mutations/🧺️bulk/${leaf}/🧬️schema/🔣️.json`)}`, any)));
  const cases = new URL(`${encodeURI(`🧪️tests/🧫️fixtures/🧬️mutations/🧺️bulk/${leaf}/`)}`, any);
  for (const name of readdirSync(cases)) {
    for (const file of ["🦠️mutation", "↩️inverse"]) {
      let value;
      try { value = read(new URL(encodeURI(`${name}/${file}/🔣️.json`), cases)); } catch { continue; }
      count += 1;
      if (!validate(value)) { failures += 1; console.log(leaf, name, file, validate.errors); }
    }
  }
}
console.log(`${count} documents, ${failures} invalid`);
process.exit(failures ? 1 : 0);

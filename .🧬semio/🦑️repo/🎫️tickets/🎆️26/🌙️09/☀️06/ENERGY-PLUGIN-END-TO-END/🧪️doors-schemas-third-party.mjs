// 🚪️ Third-party (ajv, draft-07) judgement of every door vector's payload against its leaf's JSON schema.
// node <this file> <repository root>
import { readFileSync, readdirSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const root = resolve(process.argv[2]);
const Ajv = createRequire(join(root, "package.json"))("ajv");
const subset = join(root, "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any");
const leaves = join(subset, "🧬️schema/🧬️mutations/🚪️door");
const vectors = join(subset, "🧪️tests/🧫️fixtures/🧬️mutations/🚪️door");
const read = (path) => JSON.parse(readFileSync(path, "utf8"));
let judged = 0;
const failures = [];
for (const leaf of readdirSync(vectors)) {
  const validate = new (Ajv.default ?? Ajv)({ strict: false }).compile(read(join(leaves, leaf, "🧬️schema/🔣️.json")));
  for (const vector of readdirSync(join(vectors, leaf))) {
    judged += 1;
    if (!validate(read(join(vectors, leaf, vector, "🦠️mutation/🔣️.json")))) {
      const accepted = read(join(vectors, leaf, vector, "🎯️outcome/🔣️.json")).status !== "rejected";
      if (accepted) failures.push(`${leaf}/${vector}: ${JSON.stringify(validate.errors)}`);
    }
  }
}
for (const failure of failures) console.log(failure);
console.log(`${judged} payloads, ${failures.length} problems`);
process.exit(failures.length ? 1 : 0);

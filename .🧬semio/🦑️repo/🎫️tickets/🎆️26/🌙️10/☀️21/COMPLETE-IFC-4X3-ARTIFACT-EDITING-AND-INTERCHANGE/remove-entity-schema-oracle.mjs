import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
const require = createRequire(process.cwd() + "/package.json");
const Ajv = require("ajv");
const root = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/✏️editor/";
const schema = JSON.parse(readFileSync(root + "remove-entity-at-revision.schema.json", "utf8"));
const cases = JSON.parse(readFileSync(root + "remove-entity-at-revision-cases.json", "utf8"));
const validate = new Ajv().compile(schema);
for (const row of cases) if (validate(row.action) !== row.valid) throw Error(row.name);
const max = 18446744073709551615n;
for (let exponent = 0n; exponent <= 20n; exponent++) for (const delta of [-1n, 0n, 1n]) {
  const value = 10n ** exponent + delta;
  if (value < 0n) continue;
  const actual = validate({path: "/entities/15", entityId: value.toString(), canonicalRevision: "01".repeat(32)});
  if (actual !== (value > 0n && value <= max)) throw Error("boundary " + value);
}
for (let delta = -100n; delta <= 100n; delta++) {
  const value = max + delta;
  const actual = validate({path: "/entities/15", entityId: value.toString(), canonicalRevision: "01".repeat(32)});
  if (actual !== (value > 0n && value <= max)) throw Error("u64 boundary " + value);
}
console.log(`AJV schema oracle passed ${cases.length} neutral cases and ID numeric boundaries and full revision shape`);

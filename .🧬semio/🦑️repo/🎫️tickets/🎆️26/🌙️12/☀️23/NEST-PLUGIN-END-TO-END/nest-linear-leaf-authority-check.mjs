import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const { default: Ajv } = createRequire(resolve("package.json"))("ajv");
const ajv = new Ajv({ strict: false });
const fixtures = JSON.parse(readFileSync(new URL("./nest-linear-leaf-authority.json", import.meta.url), "utf8"));
const mutationPath = "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations";
const source = process.argv[2] || ".";
const root = join(source, mutationPath);
const json = (file) => JSON.parse(readFileSync(file, "utf8"));
const aggregate = json(join(root, "🔣️.json"));
const command = join(source, "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🎮️command");
const vocabulary = json(join(command, "🧬️schema/🔣️.json"));
const verifyVerb = ajv.compile({ ...vocabulary, $ref: "#/$defs/MutationVerbPairV1" });
const verbPairs = vocabulary.$defs.MutationVerbPairV1.oneOf.map(row => row.const);
const rustVerbs = readFileSync(join(command, "🦀️.rs"), "utf8").split("pub const APPROVED_VERBS:")[1].split("];")[0];
assert.deepEqual([...rustVerbs.matchAll(/\("([a-z]+)", "([A-Za-z]+)"\)/gu)]
  .map(([, verb, record]) => ({ verb, record })), verbPairs);
assert.deepEqual(vocabulary.$defs.ApprovedMutationVerbV1.enum, verbPairs.map(row => row.verb));
const implementations = readFileSync(join(root, "📏️linear-result", "🦀️.rs"), "utf8");
assert.match(implementations, /verb: stringify!\(\$apply\)/);
assert.equal(verifyVerb({ verb: "publish", record: "Published" }), false);


for (const { folder, leaf, verb, record: action, valid, invalid } of fixtures) {
  const descriptor = json(join(root, folder, "🔣️.json"));
  assert.equal(descriptor.owner, join(mutationPath, folder));
  assert.equal(descriptor.aggregateVariant, leaf);
  assert.equal(descriptor.editable, false);
  assert.ok(verifyVerb({ verb, record: action }), `${leaf}: ${verb}/${action}`);
  assert.equal(verifyVerb({ verb, record: "Published" }), false);
  assert.ok(implementations.includes(`mutation!(${leaf}, ${verb}, "${descriptor.semanticKind}", "${action}`), leaf);

  assert.match(readFileSync(join(root, folder, "🦀️.rs"), "utf8"), new RegExp(`pub struct ${leaf}\\b`));
  const { $schema, $id, title, definitions, "x-semio-inverse-rows": rows, ...record } = json(join(root, folder, descriptor.payloadSchema));
  assert.equal(title, leaf);
  assert.ok($schema && $id?.endsWith(`/mutation/${descriptor.semanticKind}/schema.json`));
  assert.deepEqual(rows, { fixed: 1 });
  assert.deepEqual(record, aggregate.definitions[leaf]);
  for (const [key, value] of Object.entries(definitions ?? {})) {
    assert.deepEqual(value, aggregate.definitions[key]);
  }
  const verify = ajv.compile({ ...record, definitions });
  assert.ok(verify(valid), `${leaf}: ${JSON.stringify(verify.errors)}`);
  assert.equal(verify(invalid), false, leaf);
  assert.equal(verify({ ...valid, unrelated: true }), false, leaf);
}
console.log("Verified six guarded linear publication leaves, with equivalent aggregate and payload records.");

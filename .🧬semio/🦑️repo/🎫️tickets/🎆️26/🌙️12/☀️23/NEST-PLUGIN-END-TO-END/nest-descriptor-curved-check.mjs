import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const root = process.cwd();
const pairModule = resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts");
const { decodeDescriptorPairBytesV1 } = await import(pathToFileURL(pairModule).href);
const base = resolve(root, "🌎️hub/🧩️compositions/🪺️nest/🧩️component");
const { record } = decodeDescriptorPairBytesV1(readFileSync(resolve(base, "🔣️.json")), readFileSync(resolve(base, "🛂️.descriptor.semio")));
const subset = resolve(root, "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any");
const fixture = JSON.parse(readFileSync(resolve(subset, "📚️examples/🧪️tests/🧫️fixtures/🔣️.json"), "utf8"));
const examples = fixture.examples.map(({ id, label }) => ({ id, label }));
const actions = [];
function walk(value) {
  if (Array.isArray(value)) return value.forEach(walk);
  if (!value || typeof value !== "object") return;
  if (value.id === "setActiveExample" && value.args?.some((arg) => arg.id === "exampleId" && arg.schema?.options?.some((option) => option.value === "cabinet-panels"))) actions.push(value);
  Object.values(value).forEach(walk);
}
walk(record);
assert.equal(actions.length, 1);
const options = actions[0].args.find((arg) => arg.id === "exampleId").schema.options;
assert.deepEqual(options.map((option) => option.value), examples.map((row) => row.id));
for (const [index, option] of options.entries()) {
  assert.deepEqual(option.label.native, examples[index].label);
  assert.deepEqual(option.label.reuse, examples[index].label);
}
const manifestExamples = record.manifest.examples.filter((example) => example.dialect?.artifactKind === "s.nest.nest2d");
assert.deepEqual(manifestExamples.map((example) => example.id), examples.map((row) => row.id));
for (const [index, example] of manifestExamples.entries()) {
  assert.deepEqual(example.label.native, examples[index].label);
  assert.deepEqual(example.label.reuse, examples[index].label);
  assert.deepEqual(example.dialect, { artifactKind: "s.nest.nest2d", standard: "1", subset: "*" });
}
const curve = manifestExamples.at(-1);
assert.equal(curve.iconId, "ruler");
assert.match(curve.artifactJson, /^semio nest\.nest2d\.dsl v1\n/);
if (process.env.NEST_EXPECTED_CURVE_DSL) assert.equal(curve.artifactJson, readFileSync(process.env.NEST_EXPECTED_CURVE_DSL, "utf8"));
const assembly = readFileSync(resolve(subset, "✏️editor/🚀️editor-assembly/🦀️.rs"), "utf8");
const exampleSource = readFileSync(resolve(subset, "📚️examples/🛤️curved-rails/🦀️.rs"), "utf8");
assert.match(assembly, /curved_rails::ID, crate::examples::curved_rails::label\(\)/);
assert.ok(exampleSource.includes("LocalizedLabel::native(\"Curved Rails\", \"Gebogene Schienen\")"));
assert.ok(exampleSource.includes("pub const ICON: &str = \"ruler\""));
console.log("Descriptor pair, Curve example roster, localized action labels and source registry agree.");

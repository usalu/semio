import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const root = process.env.NEST_SOURCE_ROOT || process.cwd();
const pairModule = resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts");
const { decodeDescriptorPairBytesV1 } = await import(pathToFileURL(pairModule).href);
const base = resolve(root, "🌎️hub/🧩️compositions/🪺️nest/🧩️component");
const json = readFileSync(resolve(base, "🔣️.json"));
const pack = readFileSync(resolve(base, "🛂️.descriptor.semio"));
const { record } = decodeDescriptorPairBytesV1(json, pack);
const matches = [];
function walk(value) {
  if (Array.isArray(value)) return value.forEach(walk);
  if (!value || typeof value !== "object") return;
  if (value.id === "setActiveExample" && value.args?.some((arg) => arg.id === "exampleId" && arg.schema?.options?.some((option) => option.value === "cabinet-panels"))) matches.push(value);
  Object.values(value).forEach(walk);
}
walk(record);
assert.equal(matches.length, 1);
const options = matches[0].args.find((arg) => arg.id === "exampleId").schema.options;
const labels = options.map(({ value, label }) => ({ value, native: label.native, reuse: label.reuse }));
const examples = record.manifest.examples.filter((example) => example.dialect?.artifactKind === "s.nest.nest2d").map(({ id, label, iconId }) => ({ id, label, iconId }));
const hash = (bytes) => createHash("sha256").update(bytes).digest("hex");
console.log(JSON.stringify({ jsonSha256: hash(json), packSha256: hash(pack), labels, examples }, null, 2));

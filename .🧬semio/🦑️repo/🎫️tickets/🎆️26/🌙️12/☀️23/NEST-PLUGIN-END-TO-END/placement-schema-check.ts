import Ajv from "ajv";
import { readFileSync } from "node:fs";

const root = "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any";
const read = (path: string) => JSON.parse(readFileSync(root + "/" + path, "utf8"));
const row = read("🖼️scene/🧪️tests/🧫️fixtures/🔣️.json").document.placements[0];
row.pose.x = read("🧬️schema/🧬️mutations/🧪️tests/🧫️fixtures/placement-guard.json").newX;
const ajv = new Ajv({ strict: false });
const leaf = ajv.compile(read("🧬️schema/🧬️mutations/🧷️change-placement/🧬️schema/🔣️.json"));
const aggregate = ajv.compile(read("🧬️schema/🧬️mutations/🔣️.json"));
for (const payload of [{ replacement: row }, { expected: row }, { expected: row, replacement: row }]) {
  if (!leaf(payload) || !aggregate({ ChangePlacement: payload })) throw Error("valid placement event rejected");
}
for (const payload of [{}, { replacement: row, extra: 1 }, { expected: 5 }]) {
  if (leaf(payload) || aggregate({ ChangePlacement: payload })) throw Error("invalid placement event accepted");
}
console.log("Ajv validated leaf and aggregate placement event shapes.");

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";

const root = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts";
const names = ["💾️binary", "🔤️txt", "📝️md", "🌦️epw", "⚡️idf"];
const definitions = names.map((name) => JSON.parse(readFileSync(`${root}/${name}/📜️artifact-definition.json`, "utf8")));
const ajv = new Ajv();
const validate = ajv.compile({ type: "array", items: { type: "object", required: ["id", "dependencies"], properties: { id: { type: "string" }, dependencies: { type: "array", items: { type: "string" }, uniqueItems: true } } } });
const unresolved = (rows) => {
  assert.ok(validate(rows), JSON.stringify(validate.errors));
  const available = new Set(rows.map(({ id }) => id));
  return rows.flatMap(({ id, dependencies }) => dependencies.filter((dependency) => !available.has(dependency)).map((dependency) => `${id} -> ${dependency}`)).sort();
};
assert.deepEqual(unresolved(definitions.filter(({ id }) => id !== "s.stdio.txt")), ["s.stdio.epw -> s.stdio.txt", "s.stdio.md -> s.stdio.txt"]);
assert.deepEqual(unresolved(definitions), []);
assert.deepEqual(definitions.find(({ id }) => id === "s.stdio.txt").dependencies, ["s.stdio.binary"]);
console.log("Stdio dependency closure validated with Ajv");

/** 🧾️ Third-party JSON Schema oracle (Ajv): the fixtures and every leaf payload satisfy the committed schemas. Run with `node`. */
const { readFileSync, readdirSync } = require("node:fs");
const { join, resolve } = require("node:path");

const subset = resolve(__dirname, "..");
const root = process.argv[2];
const Ajv = require(require.resolve("ajv", { paths: [root] }));
const read = (...path) => JSON.parse(readFileSync(join(subset, ...path), "utf8"));
const compile = (...path) => new Ajv({ strict: false, allErrors: true }).compile(read(...path));
const check = (validate, value, name, failed) => validate(value) || failed.push(`${name}: ${JSON.stringify(validate.errors.slice(0, 3))}`);

const fixtures = read("🧪️tests", "🧫️fixtures", "🔣️.json");
const snapshot = compile("🧬️schema", "📸️snapshot", "🔣️.json");
const union = compile("🧬️schema", "🧬️mutations", "🔣️.json");
const folders = readdirSync(join(subset, "🧬️schema", "🧬️mutations"), { withFileTypes: true }).filter((entry) => entry.isDirectory());
const failed = [];
check(snapshot, fixtures.base, "base", failed);
for (const item of fixtures.cases) {
  check(snapshot, item.after, `${item.name} after`, failed);
  check(union, item.mutation, `${item.name} mutation`, failed);
  const kind = item.mutation.mutation.replace(/[A-Z]/g, (letter) => `-${letter.toLowerCase()}`);
  const folder = folders.find((entry) => entry.name.replace(/^[^a-z]+/u, "") === kind);
  const { mutation, ...payload } = item.mutation;
  check(compile("🧬️schema", "🧬️mutations", folder.name, "🧬️schema", "🔣️.json"), payload, `${item.name} payload`, failed);
}
console.log(JSON.stringify({ checked: fixtures.cases.length, failed }));

import {strict as assert} from "node:assert";
import {readdir} from "node:fs/promises";
import {join} from "node:path";
const folder = join(import.meta.dirname, "acceptance", "scenarios");
const files = (await readdir(folder)).filter(name => name.endsWith(".ts")).sort();
const byId = new Map<string, () => unknown>();
for (const file of files) {
  const {scenario} = await import(join(folder, file));
  assert.equal(typeof scenario.run, "function", file);
  assert.ok(scenario.id && !byId.has(scenario.id), file);
  byId.set(scenario.id, scenario.run);
}
assert.ok(byId.has("import") && byId.has("stored-version-copy"));
console.log(JSON.stringify({scenarios: byId.size, import: byId.has("import")}));

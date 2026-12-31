import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";

const fixture = JSON.parse(await readFile(process.argv[2] ?? new URL("./buffer-view-remapping-fixture.json", import.meta.url), "utf8"));
const valueSchema = {
  $id: "ordered-value",
  anyOf: [
    { type: "array", prefixItems: [{const:"null"}], minItems:1, maxItems:1 },
    { type: "array", prefixItems: [{const:"number"}, {type:"number"}], minItems:2, maxItems:2 },
    { type: "array", prefixItems: [{const:"string"}, {type:"string"}], minItems:2, maxItems:2 },
    { type: "array", prefixItems: [{const:"object"}, {type:"array", items:{type:"array", prefixItems:[{type:"string"}, {$ref:"ordered-value"}], minItems:2, maxItems:2}}], minItems:2, maxItems:2 }
  ]
};
const validate = new Ajv({strict:false}).compile(valueSchema);
const known = new Set(["EXT_meshopt_compression", "KHR_materials_unlit"]);
const copy = value => structuredClone(value);
function replay(test) {
  const views = copy(test.views);
  if (test.primary === null) return views;
  if ([...test.used, ...test.required].some(name => !known.has(name))) throw Error("unknown-declared-extension");
  const swap = n => n === 0 ? test.primary : n === test.primary ? 0 : n;
  for (const [, fields] of views) {
    const core = fields.find(([name]) => name === "buffer");
    assert.equal(core?.[1][0], "number");
    core[1][1] = swap(core[1][1]);
    const extensions = fields.find(([name]) => name === "extensions")?.[1];
    if (extensions?.[0] !== "object") continue;
    for (const [name, data] of extensions[1]) {
      if (name !== "EXT_meshopt_compression") continue;
      if (data[0] !== "object") throw Error("invalid-selector");
      const selector = data[1].find(([key]) => key === "buffer");
      if (!selector || selector[1][0] !== "number") throw Error("invalid-selector");
      selector[1][1] = swap(selector[1][1]);
    }
  }
  return views;
}
for (const test of fixture.cases) {
  for (const value of [...test.views, ...(test.expected ?? [])]) assert.ok(validate(value), JSON.stringify(validate.errors));
  const before = JSON.stringify(test.views);
  if (test.error) assert.throws(() => replay(test), error => error.message === test.error, test.name);
  else assert.deepEqual(replay(test), test.expected, test.name);
  assert.equal(JSON.stringify(test.views), before, test.name + " source remains unchanged");
}
console.log(`Ajv validated tagged values; independent ordered replay passed ${fixture.cases.length} cases including duplicates, refusal and untouched input.`);

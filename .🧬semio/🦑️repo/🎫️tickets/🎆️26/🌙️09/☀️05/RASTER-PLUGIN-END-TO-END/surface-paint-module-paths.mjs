import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";

const fixture = JSON.parse(await readFile(new URL("./surface-paint-module-paths.json", import.meta.url), "utf8"));
for (const row of [...fixture.modules.map(item => ({ ...item, owner: fixture.owner })), fixture.nested]) {
  const owner = await readFile(row.owner, "utf8");
  assert(owner.includes('#[path = "' + row.path + '"]\npub mod ' + row.name + ';'), row.name + " declaration");
  const source = await readFile(resolve(dirname(row.owner), row.path), "utf8");
  for (const name of row.public) assert(new RegExp('\\bpub\\s+(?:(?:struct|enum|type|fn)\\s+)' + name + '\\b').test(source), row.name + "." + name + " must be public");
}
const patch = await readFile(resolve(dirname(fixture.nested.owner), fixture.nested.path), "utf8");
const model = await readFile(fixture.owner, "utf8");
assert(patch.includes("crate::gradient_color("));
assert(model.includes("pub fn gradient_color("));
console.log("Surface paint model module paths and cross-crate exports verified");

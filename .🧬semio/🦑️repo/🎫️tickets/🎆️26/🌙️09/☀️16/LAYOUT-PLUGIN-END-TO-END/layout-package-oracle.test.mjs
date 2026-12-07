/** 🧪 Exercises the package oracle with independent ZIP bytes from Python. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { validatePackageAssets } from "./layout-package-oracle.mjs";

const directory = process.argv[2];
assert.ok(directory, "pass the generated fixture directory");
const fixture = JSON.parse(readFileSync(new URL("./layout-package-oracle.json", import.meta.url), "utf8"));
const expected = fixture.links.map(id => ({ id, digest: fixture.source.digest }));
for (const row of fixture.cases) {
  const bytes = readFileSync(join(directory, row.id + ".zip"));
  if (row.want === "ok") {
    assert.deepEqual(validatePackageAssets(bytes, expected), { linkedAssets: 2, payloads: 1 });
  } else {
    assert.throws(() => validatePackageAssets(bytes, expected), error => error.message.includes(row.want), row.id);
  }
}
console.log(fixture.cases.length + " package integrity fixtures passed");

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const law = JSON.parse(await readFile(process.argv[2], "utf8"));
const owner = new URL("https://package.invalid/" + law.base + "/scene.gltf");
for (const { uri, path } of law.cases) {
  const resolved = new URL(uri, owner);
  const local = resolved.origin === owner.origin && resolved.pathname !== owner.pathname;
  const expected = local ? decodeURIComponent(resolved.pathname.slice(1)) : null;
  assert.equal(path, expected, uri);
}
console.log(law.cases.length + " package URI paths matched the Web URL parser");

/** 🧭️ Resolves a release chunk URL for an exact-build browser probe. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const [attribution, kind, entry] = process.argv.slice(2);
const source = {
  head: ["staffage-head:", `/${entry}/🔣️.json.mjs`],
  asset: ["staffage-asset:", `/${entry}/🔣️.json.mjs`],
  manifest: ["staffage-document:", "/🗂️catalog/🔣️.json.mjs"],
}[kind];
assert(source, "Specify head, asset or manifest");
const chunks = JSON.parse(await readFile(attribution, "utf8"));
const matches = chunks.filter(({ facade, modules }) => [facade, ...modules.map(({ id }) => id)].some((id) => {
  const path = id?.replaceAll("\\", "/");
  return path?.includes(source[0]) && path.endsWith(source[1]);
}));
assert.equal(matches.length, 1, `Expected one ${kind} chunk for ${entry ?? "catalog"}, found ${matches.length}`);
console.log(`/${matches[0].file}`);

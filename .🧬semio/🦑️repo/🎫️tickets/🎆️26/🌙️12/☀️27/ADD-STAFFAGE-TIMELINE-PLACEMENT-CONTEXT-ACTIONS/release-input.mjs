/** 🧭️ Resolves the release asset and manifest URLs from Vite chunk attribution. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const [file, input] = process.argv.slice(2);
const owner = {
  manifest: ["staffage-document:", "/🗂️catalog/🔣️.json.mjs"],
  walker: ["staffage-asset:", "/walking-commuter/🔣️.json.mjs"],
}[input];
assert(owner, "Specify manifest or walker");
const chunks = JSON.parse(await readFile(file, "utf8"));
const matches = chunks.filter(({ facade, modules }) => [facade, ...modules.map(({ id }) => id)].some((id) => {
  const normalized = id?.replaceAll("\\", "/");
  return normalized?.includes(owner[0]) && normalized.endsWith(owner[1]);
}));
assert.equal(matches.length, 1, `Expected one ${input} chunk, found ${matches.length}`);
console.log(`/${matches[0].file}`);

/** 📦️ Cross-checks Layout's generated archive with the installed fflate reader. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { unzipSync, zipSync } from "fflate";

const [fixturePath, outputPath] = process.argv.slice(2);
const { names } = JSON.parse(readFileSync(fixturePath, "utf8"));
const filenames = [...names.map(({ name }) => name), "document.json", "preflight-report.json", "package-manifest.json"];
const originals = Object.fromEntries(filenames.map(name => [name, new Uint8Array()]));
const reference = unzipSync(zipSync(originals, { level: 0 }));
const layout = unzipSync(readFileSync(outputPath));
assert.deepEqual(Object.keys(layout), filenames);
for (const name of filenames) assert.deepEqual(layout[name], reference[name], name);
console.log(`fflate independently opened all ${filenames.length} page and package members`);

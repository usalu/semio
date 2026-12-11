import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { fileSha256V1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts";

const folder = process.argv[2];
const { cases, cancel } = JSON.parse(readFileSync(new URL("./renderer-wasm-digest-proof.json", import.meta.url), "utf8"));
const hashes = JSON.parse(readFileSync(join(folder, "hashes.json"), "utf8"));
for (const { id } of cases) assert.equal(await fileSha256V1(join(folder, id)), hashes[id]);
const path = join(folder, cancel);
const cancelled = AbortSignal.abort();
await assert.rejects(fileSha256V1(path, cancelled), { name: "AbortError" });
const controller = new AbortController();
const reading = fileSha256V1(path, controller.signal);
controller.abort();
await assert.rejects(reading, { name: "AbortError" });
assert.equal(await fileSha256V1(path), hashes[cancel]);
console.log("2 independent SHA-256 cases and 2 cancelled reads passed");

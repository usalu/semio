import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";

const fixture = JSON.parse(readFileSync(new URL("./🔣️.json", import.meta.url), "utf8"));
const source = Buffer.from(Array.from({ length: fixture.length }, (_, index) => index % fixture.modulus));
assert.equal(createHash("sha256").update(source).digest("hex"), fixture.sha256);
assert.equal(source.subarray(16380, 16400).toString("hex"), fixture.crossPageHex);
console.log("Node verified original-payload fixture and cross-page range");

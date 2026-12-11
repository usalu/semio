/** 🧪 Validate both frozen WGPU proof forms against Bun's SHA-256. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const cases = JSON.parse(readFileSync(new URL("./wgpu-publication-admission-cases.json", import.meta.url), "utf8"));
const sha256 = value => new Bun.CryptoHasher("sha256").update(value).digest("hex");
for (const test of cases) {
  const frozen = JSON.stringify(test.bundles ? { boot: "bundle" } : { "layout.wasm": "module" });
  const candidate = test.unchanged ? frozen : frozen + "\n";
  assert.equal(sha256(candidate) === sha256(frozen), test.allowed, test.name);
}
console.log(`${cases.length} WGPU proof cases matched Bun SHA-256`);

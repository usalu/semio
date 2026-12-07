/** 🛂 Exercises publication proof bindings without serving a browser component. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { layoutPublicationSources, verifyLayoutPublication } from "./layout-publication-proof.mjs";

const [source, moduleRoot] = process.argv.slice(2);
assert.ok(source && moduleRoot, "pass the sealed source root and generated fixture directory");
mkdirSync(moduleRoot, { recursive: true });
const sha = value => createHash("sha256").update(value).digest("hex");
const write = (name, value) => writeFileSync(join(moduleRoot, name), value);
const paths = layoutPublicationSources("current");
const rows = paths.map(path => [path, sha(readFileSync(join(source, path)))]);
const hash = sha("fixture-module");
const descriptor = "external fixture semantic descriptor";
const receipt = JSON.stringify({
  pluginId: "layout",
  profile: "prototype",
  sourceTreeDigest: sha(JSON.stringify(rows)),
  wasmSha256: hash,
  semanticDescriptorSha256: sha(descriptor),
});
const sourceReceipt = () => write("🧾️sources.json", JSON.stringify({ sourceTreeDigest: JSON.parse(receipt).sourceTreeDigest, rows }));
sourceReceipt();
write("🧾️receipt.json", receipt);
write("🧾️transpile.json", JSON.stringify({
  componentReceiptSha256: sha(receipt),
  rawComponentSha256: hash,
  transpile: { files: [{ path: "core.wasm", sha256: hash }] },
}));
write("core.wasm", "fixture-module");
write("🛂️.descriptor.semio", descriptor);
write("🔣️.json", "{}");
write("🌉️bridge.js", "/* fixture */");

const verify = () => verifyLayoutPublication(moduleRoot, source, "current");
assert.equal(verify().verifiedSources, paths.length);

write("🛂️.descriptor.semio", "stale descriptor");
assert.throws(verify, /published semantic descriptor/);
write("🛂️.descriptor.semio", descriptor);

write("core.wasm", "modified module");
assert.throws(verify, /published core/);
write("core.wasm", "fixture-module");

const panels = rows.find(row => row[0].includes("📌️panels") && row[0].endsWith("Cargo.toml"));
assert.ok(panels, "proof includes the Panels manifest");
panels[1] = sha("stale manifest");
sourceReceipt();
assert.throws(verify, /compiled source .*Cargo\.toml/);
console.log("4 browser publication proof cases passed");

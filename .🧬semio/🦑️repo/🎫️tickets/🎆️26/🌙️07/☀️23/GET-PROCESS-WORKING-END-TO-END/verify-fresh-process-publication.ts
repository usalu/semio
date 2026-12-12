/** 🔍 Verifies the production browser receipt and the bytes served by the fresh Process playground. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { verifyServedSha256 } from "./publication-assets";

const root = resolve(import.meta.dir, "../../../../../../..");
const os = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules");
const load = (relativePath: string) => import(pathToFileURL(join(os, relativePath)).href);
const { builtPluginModulesRootIn } = await load("🧑‍💻dev/♻️activation/🟦️.ts");
const { COMPONENT_RECEIPT_FILE, readComponentReceiptV1 } = await load("🔌️plugin/🖨️describe/🏷️component-receipt/🟦️.ts");
const { MODULE_BRIDGE_FILE, MODULE_PLUGIN_ROUTE } = await load("🔌️plugin/📇️registry/📦️deployment/🟦️.ts");
const { verifyBrowserReceiptV1 } = await load("🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️browser-receipt/🟦️.ts");
const { artifactFiles } = await load("🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts");
const modules = builtPluginModulesRootIn(root, "prototype");
const directory = "🏭️process";
const publication = join(modules, directory);
const receiptPath = join(publication, COMPONENT_RECEIPT_FILE);
const inventory = join(modules, ".r", directory, "receipt.json");
const inventoryBytes = readFileSync(inventory);
const proof = JSON.parse(inventoryBytes.toString("utf8"));
const component = readComponentReceiptV1(receiptPath);
const base = new URL(process.env.PROCESS_URL ?? "http://127.0.0.1:6022/");
assert.equal(base.origin, "http://127.0.0.1:6022");
assert.equal(component.pluginId, "process");
assert.notDeepEqual(
  [component.sourceTreeDigest, component.provenanceSha256],
  ["a52f875af69458eef44e9342e4e90669ddecbbbe9bbc0f883fae739f0278ba62", "5cf5ee1af1a9ee6038eb21811c27cb4cf2b58c3baeb55d5f8f06843474b658fa"],
  "The server still has the retained V11 source and provenance receipt",
);
assert.equal(component.profile, "prototype");
assert.equal(proof.identity.plugin, component.pluginId);
assert.equal(proof.identity.profile, component.profile);
assert.equal(component.packageId, "semio:process");
assert.equal(proof.identity.package, "semio-hub-process-component");
assert.equal(proof.identity.sourceTreeDigest, component.sourceTreeDigest);
assert.equal(proof.identity.provenanceSha256, component.provenanceSha256);
assert.equal(proof.identity.sourceCutDigest, null, "Expected the production receipt from the normal dev path");
assert.ok(proof.files.some(({ path }: { path: string }) => path.endsWith(".wasm")), "Missing published WASM");
const files = artifactFiles(publication);
assert.ok(files.delete(".semio-artifact.json"), "Missing managed artifact marker");
assert.ok(await verifyBrowserReceiptV1(files, proof, proof.identity), "Incorrect local artifact bytes or roster");
for (const name of [COMPONENT_RECEIPT_FILE, MODULE_BRIDGE_FILE, "🛂️.descriptor.semio", "🧾️transpile.json"]) {
  assert.ok(files.has(name), `Missing published ${name}`);
}
const descriptor = proof.files.find(({ path }: { path: string }) => path === "🛂️.descriptor.semio");
assert.equal(descriptor.sha256, component.semanticDescriptorSha256);
const receiptSha = createHash("sha256").update(readFileSync(receiptPath)).digest("hex");
const transpile = JSON.parse(readFileSync(join(publication, "🧾️transpile.json"), "utf8"));
assert.equal(transpile.componentReceiptSha256, receiptSha);
assert.equal(transpile.rawComponentSha256, component.wasmSha256);
assert.equal(transpile.profile, component.profile);
for (const row of proof.files as { path: string; sha256: string }[]) {
  const relativePath = row.path.split("/").map(encodeURIComponent).join("/");
  await verifyServedSha256(new URL(`${MODULE_PLUGIN_ROUTE}/${directory}/${relativePath}`, base), row.sha256);
}
assert.deepEqual(readFileSync(inventory), inventoryBytes, "Browser publication changed during network verification");
console.log(JSON.stringify({
  receiptPath, browserReceiptPath: inventory, browserReceiptSha256: createHash("sha256").update(inventoryBytes).digest("hex"),
  wasmSha256: component.wasmSha256, descriptorSha256: descriptor.sha256,
  sourceTreeDigest: component.sourceTreeDigest, provenanceSha256: component.provenanceSha256,
  files: proof.files.length, bytes: proof.files.reduce((sum: number, row: { bytes: number }) => sum + row.bytes, 0), url: base.href,
}));

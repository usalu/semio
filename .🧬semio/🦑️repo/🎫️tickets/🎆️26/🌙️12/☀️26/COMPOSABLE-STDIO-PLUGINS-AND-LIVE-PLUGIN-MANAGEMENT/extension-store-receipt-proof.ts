import { extensionPackageFixtureV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏪️store/📥️installation/🧪️tests/🧫️fixtures/🟦️.ts";
import assert from "node:assert/strict";
import { fetchPackageDescriptor } from "@semio-tech/framework";
import { APP_CHANNEL_VERSION } from "@semio-tech/framework/app-channel";
import { componentPackageReceiptSource } from "@semio-tech/framework-plugin/receipt";
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createExtensionStore, EXTENSION_STATIC_ROUTE, packExtensionPackage, webMaterialize } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏪️store/📥️installation/🟦️.ts";
import archive from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏪️store/📥️installation/🧪️tests/🧫️fixtures/📦️archive.json" with { type: "json" };

export async function proveExtensionReceiptAdmission(realMaterializer: boolean) {
  const root = mkdtempSync(join(import.meta.dirname, "🗑️generated", "gr-"));
  const encoder = new TextEncoder();
  const sha256 = (bytes: Uint8Array) => new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
  const descriptor = archive.descriptor;
  assert.equal(descriptor.executionProtocol.appChannelVersion, APP_CHANNEL_VERSION);
  const input = extensionPackageFixtureV1();
  const { manifest, componentWasm: wasm, evidence } = input;
  const wasmSha256 = sha256(wasm);
  assert.throws(() => packExtensionPackage({ ...input, componentWasm: Uint8Array.of(...wasm, 0) }), /does not bind/);
  assert.throws(() => packExtensionPackage({ ...input, evidence: { ...evidence, descriptorPack: Uint8Array.of(...evidence.descriptorPack, 0) } }), /canonical|trailing|decode/);
  assert.throws(() => packExtensionPackage({ ...input, manifest: { ...manifest, dependencies: [{ pluginId: "space", version: "=9.0.0" }] } }), /does not bind/);
  assert.throws(() => packExtensionPackage({ ...input, manifest: { ...manifest, capabilities: ["read"] } }), /does not bind/);
  assert.throws(() => packExtensionPackage({ ...input, manifest: { ...manifest, label: { ...manifest.label, native: { ...manifest.label.native, en: "Other" } } } }), /does not bind/);
  const store = createExtensionStore({ installRoot: root, repoRoot: process.cwd(), materializer: realMaterializer ? webMaterialize : async input => {
    writeFileSync(join(input.outDir, "module.js"), "export {};");
    return { moduleUrl: input.moduleDirectoryUrl + "/module.js" };
  } });
  const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
    const path = decodeURIComponent(new URL(request.url).pathname);
    if (!path.startsWith(EXTENSION_STATIC_ROUTE + "/")) return new Response(null, { status: 404 });
    return new Response(Bun.file(join(root, path.slice(EXTENSION_STATIC_ROUTE.length + 1))));
  } });
  try {
    const installed = await store.installFromBytes(packExtensionPackage(input));
    const moduleUrl = new URL(installed.moduleUrl, server.url).href;
    const bridge = await fetch(moduleUrl);
    assert.equal(bridge.ok, true);
    const originalBridge = await bridge.text();
    const admitted = await fetchPackageDescriptor(manifest.extensionId, moduleUrl, componentPackageReceiptSource);
    assert.deepEqual([admitted.manifest.pluginId, admitted.packageId, admitted.componentSha256], [manifest.extensionId, descriptor.packageId, wasmSha256]);
    assert.deepEqual(admitted.manifest.tags, descriptor.manifest.tags);
    const update = await store.installFromBytes(packExtensionPackage({ ...input, assets: new Map([["new.txt", encoder.encode("second generation")]]) }));
    assert.notEqual(update.moduleUrl, installed.moduleUrl);
    assert.equal((await store.listInstalled())[0]?.moduleUrl, update.moduleUrl);
    assert.equal(await (await fetch(moduleUrl)).text(), originalBridge);
    await store.uninstall(manifest.extensionId);
    assert.equal((await fetchPackageDescriptor(manifest.extensionId, moduleUrl, componentPackageReceiptSource)).componentSha256, wasmSha256);
  } finally {
    server.stop(true);
    rmSync(root, { recursive: true, force: true });
  }
}

if (import.meta.main) {
  await proveExtensionReceiptAdmission(true);
  console.log("Passed production browser materialization and installed compiler receipt admission");
}

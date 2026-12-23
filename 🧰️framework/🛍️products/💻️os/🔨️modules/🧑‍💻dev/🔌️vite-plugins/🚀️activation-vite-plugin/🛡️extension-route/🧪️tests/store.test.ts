import { expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createExtensionStore, packExtensionPackage } from "../../../../../🔌️plugin/🏪️store/📥️installation/🟦️.ts";
import { completedStoreInstallationV1, createExtensionPublicationGateV1 } from "../🟦️.ts";

test("explicit store replacements share the route generation owner", async () => {
  const root = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "semio-store-gate-"));
  const gate = createExtensionPublicationGateV1(); let built = false;
  try {
    const store = createExtensionStore({ installRoot: root, repoRoot: root, mutate: work => gate.write(work), materializer: async input => {
      built = true; writeFileSync(join(input.outDir,"component.wasm"),input.wasmBytes); writeFileSync(join(input.outDir,"🌉️bridge.js"),"export {};");
      return {moduleUrl:`/🧩️extension-modules/${input.directoryName}/🌉️bridge.js`};
    } });
    const manifest = {extensionId:"fixture",directoryName:"🧩️fixture",label:{native:{en:"Fixture",de:"Fixture"},reuse:{en:"Fixture",de:"Fixture"}},version:"1.2.3",extends:"s",capabilities:[],contributions:[],packageFormat:1};
    const directory = join(root, manifest.directoryName);
    const artifactMarker = join(directory, ".semio-artifact.json");
    const moduleUrl = `/🧩️extension-modules/${manifest.directoryName}/🌉️bridge.js`;
    mkdirSync(directory);
    writeFileSync(artifactMarker, JSON.stringify({ owner: "development-extension:fixture" }));
    writeFileSync(join(directory, "📥️install.json"), JSON.stringify({ ...manifest, moduleUrl, packageHash: "0".repeat(64), installedAt: 1 }));
    const bytes = packExtensionPackage({ manifest, descriptor: { manifest: { pluginId: manifest.extensionId, version: manifest.version } }, componentWasm: new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0]) });
    const release = await gate.read();
    const pending = store.installFromBytes(bytes);
    await new Promise(resolve => setTimeout(resolve,10));
    expect(built).toBe(false);
    expect(existsSync(artifactMarker)).toBe(true);
    release();
    const installed = await pending;
    expect(built).toBe(true);
    expect(completedStoreInstallationV1(installed, { pluginId: manifest.extensionId, directoryName: manifest.directoryName, moduleUrl },
      existsSync(artifactMarker), existsSync(join(directory, "🌉️bridge.js")), existsSync(join(directory, "component.wasm")))).toBe(true);
    const releaseAgain = await gate.read();
    const remove = store.uninstall("fixture");
    await new Promise(resolve => setTimeout(resolve,10));
    expect(existsSync(join(root,manifest.directoryName,"📥️install.json"))).toBe(true);
    releaseAgain(); await remove;
    expect(existsSync(join(root,manifest.directoryName))).toBe(false);
  } finally { rmSync(root,{recursive:true,force:true}); }
});

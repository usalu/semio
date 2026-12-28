import { expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { createExtensionStore, EXTENSION_PACKAGE_DIRECTORY, packExtensionPackage, readCurrentInstalledExtension, readInstalledExtensionGeneration } from "../../../../../🔌️plugin/🏪️store/📥️installation/🟦️.ts";
import { extensionPackageFixtureV1 } from "../../../../../🔌️plugin/🏪️store/📥️installation/🧪️tests/🧫️fixtures/🟦️.ts";
import { createExtensionPublicationGateV1 } from "../🟦️.ts";

test("explicit store replacements share the route generation owner", async () => {
  const root = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "sg-"));
  const gate = createExtensionPublicationGateV1(); let built = false;
  const publishing = Promise.withResolvers<void>();
  try {
    const store = createExtensionStore({ installRoot: root, repoRoot: root, mutate: work => {
      publishing.resolve();
      return gate.write(work);
    }, materializer: async input => {
      built = true; writeFileSync(join(input.outDir,"component.wasm"),input.wasmBytes); writeFileSync(join(input.outDir,"🌉️bridge.js"),"export {};");
      return {moduleUrl:`${input.moduleDirectoryUrl}/🌉️bridge.js`};
    } });
    const manifest = {extensionId:"fixture",directoryName:"🧩️fixture",label:{native:{en:"Fixture",de:"Fixture"},reuse:{en:"Fixture",de:"Fixture"}},version:"1.2.3",extends:"s",capabilities:[],dependencies:[{pluginId:"s",version:"=1.0.0"}],topicContributions:[],contributions:[],packageFormat:1};
    const directory = join(root, manifest.directoryName);
    const artifactMarker = join(directory, ".semio-artifact.json");
    mkdirSync(directory);
    writeFileSync(artifactMarker, JSON.stringify({ owner: "development-extension:fixture" }));
    const bytes = packExtensionPackage(extensionPackageFixtureV1({ manifest }));
    const initial = await store.roster();
    expect(initial.revision).toBe(0);
    expect(initial.extensions).toEqual([]);
    const release = await gate.read();
    const pending = store.installFromBytes(bytes);
    try {
      await publishing.promise;
      expect(built).toBe(true);
      expect(readCurrentInstalledExtension(root, manifest.directoryName)).toBeUndefined();
      expect(existsSync(artifactMarker)).toBe(true);
    } finally { release(); }
    const installed = await pending;
    expect(built).toBe(true);
    const published = await store.roster();
    expect(published.storeId).toBe(initial.storeId);
    expect(published.revision).toBe(1);
    expect(published.extensions).toEqual([installed]);
    expect(await store.installFromBytes(bytes)).toEqual(installed);
    expect(await store.roster()).toEqual(published);
    expect(installed.moduleUrl).toContain(`/${EXTENSION_PACKAGE_DIRECTORY}/${manifest.directoryName}/${installed.packageHash}/`);
    expect(readInstalledExtensionGeneration(root,manifest.directoryName,installed.packageHash)).toEqual(installed);
    expect(readCurrentInstalledExtension(root,manifest.directoryName)).toEqual(installed);
    expect(existsSync(artifactMarker)).toBe(true);
    const releaseAgain = await gate.read();
    const remove = store.uninstall("fixture");
    await new Promise(resolve => setTimeout(resolve,10));
    expect(readCurrentInstalledExtension(root,manifest.directoryName)).toEqual(installed);
    releaseAgain(); await remove;
    const withdrawn = await store.roster();
    expect(withdrawn.storeId).toBe(initial.storeId);
    expect(withdrawn.revision).toBe(2);
    expect(withdrawn.extensions).toEqual([]);
    expect(readCurrentInstalledExtension(root,manifest.directoryName)).toBeUndefined();
    expect(readInstalledExtensionGeneration(root,manifest.directoryName,installed.packageHash)).toEqual(installed);
    expect(existsSync(artifactMarker)).toBe(true);
    writeFileSync(join(root, EXTENSION_PACKAGE_DIRECTORY, ".roster.json"), JSON.stringify({ ...withdrawn, revision: -1 }));
    await expect(store.roster()).rejects.toThrow(/Invalid extension roster/);
  } finally { rmSync(root,{recursive:true,force:true}); }
});


test("independent processes serialize durable roster mutations", async () => {
  const root = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "sg-process-"));
  try {
    const store = createExtensionStore({ installRoot: root, repoRoot: root, materializer: async input => {
      writeFileSync(join(input.outDir, "component.wasm"), input.wasmBytes);
      writeFileSync(join(input.outDir, "bridge.js"), "export {};");
      return { moduleUrl: input.moduleDirectoryUrl + "/bridge.js" };
    } });
    const base = { label: { native: { en: "Fixture", de: "Fixture" }, reuse: { en: "Fixture", de: "Fixture" } }, version: "1.2.3", extends: "s", capabilities: [], dependencies: [{ pluginId: "s", version: "=1.0.0" }], topicContributions: [], contributions: [], packageFormat: 1 };
    for (const [extensionId, directoryName] of [["one", "🧩️one"], ["two", "🧱️two"]]) {
      const manifest = { ...base, extensionId: extensionId!, directoryName: directoryName! };
      await store.installFromBytes(packExtensionPackage(extensionPackageFixtureV1({ manifest })));
    }
    const before = await store.roster();
    expect(before.revision).toBe(2);
    const helper = fileURLToPath(new URL("./store-process.ts", import.meta.url));
    const children = ["one", "two"].map(id => Bun.spawn([process.execPath, helper, root, id], { stdout: "pipe", stderr: "pipe" }));
    const results = await Promise.all(children.map(async child => ({ code: await child.exited, stderr: await new Response(child.stderr).text() })));
    expect(results).toEqual([{ code: 0, stderr: "" }, { code: 0, stderr: "" }]);
    const after = await store.roster();
    expect(after.storeId).toBe(before.storeId);
    expect(after.revision).toBe(4);
    expect(after.extensions).toEqual([]);
  } finally { rmSync(root, { recursive: true, force: true }); }
});

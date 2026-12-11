import { test, expect } from "bun:test";
import { mkdtempSync, writeFileSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
const mod = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏪️store/📥️installation/🟦️.ts"));
const manifest = { extensionId: "flow.math", directoryName: "🧮️flow-math", label: { native: { en: "Flow Math", de: "Flow Mathematik" }, reuse: { en: "Flow Math", de: "Flow Mathematik" } }, version: "1.0.0", extends: "flow", capabilities: [], contributions: [], packageFormat: 1 };
test("repeat and update preserve custody", async () => {
  const root = mkdtempSync(join(tmpdir(), "extension-idempotency-"));
  try {
    let writes = 0;
    const store = mod.createExtensionStore({ installRoot: root, repoRoot: root, materializer: async (input: any) => { writes++; writeFileSync(join(input.outDir, mod.EXTENSION_COMPONENT_FILE), input.wasmBytes); return { moduleUrl: `${mod.EXTENSION_STATIC_ROUTE}/${input.directoryName}/${mod.EXTENSION_COMPONENT_FILE}` }; } });
    const one = mod.packExtensionPackage({ manifest, componentWasm: new Uint8Array([0, 97, 115, 109, 1]) });
    const first = await store.installFromBytes(one);
    expect(await store.installFromBytes(one)).toEqual(first);
    expect(writes).toBe(1);
    const dir = join(root, manifest.directoryName);
    const meta = join(dir, mod.EXTENSION_INSTALL_META);
    writeFileSync(meta, JSON.stringify({ ...first, installedAt: 1 }));
    const two = mod.packExtensionPackage({ manifest, componentWasm: new Uint8Array([0, 97, 115, 109, 2]) });
    const second = await store.installFromBytes(two);
    expect(second.packageHash).not.toBe(first.packageHash);
    expect(second.installedAt).toBeGreaterThan(1);
    expect(writes).toBe(2);
    expect([...readFileSync(join(dir, mod.EXTENSION_COMPONENT_FILE))]).toEqual([0, 97, 115, 109, 2]);
    writeFileSync(join(dir, mod.EXTENSION_COMPONENT_FILE), "bad");
    await expect(store.installFromBytes(two)).rejects.toThrow(/installation/);
    expect(writes).toBe(2);
    writeFileSync(meta, JSON.stringify({ ...second, extensionId: "other" }));
    await expect(store.installFromBytes(two)).rejects.toThrow(/owned/);
    expect(writes).toBe(2);
  } finally { rmSync(root, { recursive: true, force: true }); }
});

import { expect, test } from "bun:test";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import Ajv2020 from "ajv/dist/2020";
import snapshotSchema from "../../../../../../../🧰️framework/🔨️modules/🎠️kernel/🔌️plugin-source/🧬️schema/📦️extension-snapshot.json" with { type: "json" };
import { createExtensionSource } from "../../../../../../../🧰️framework/🔨️modules/🎠️kernel/🔌️plugin-source/🟦️.ts";
import { EXTENSION_PACKAGE_DIRECTORY, createExtensionStore, nativeMaterialize, packExtensionPackage } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏪️store/📥️installation/🟦️.ts";
import { installedExtensionMetadata } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏪️store/📥️installation/🏷️metadata/🟦️.ts";
import { extensionPackageFixtureV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏪️store/📥️installation/🧪️tests/🧫️fixtures/🟦️.ts";

test("installed extension snapshots carry the receipt-bound tags and exact pins", async () => {
  const generated = join(import.meta.dirname, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "metadata-"));
  try {
    const tags = ["tools", "viewers"];
    const input = extensionPackageFixtureV1({ tags });
    const store = createExtensionStore({ installRoot: root, repoRoot: root, materializer: nativeMaterialize });
    const installed = await store.installFromBytes(packExtensionPackage(input));
    const directory = join(root, EXTENSION_PACKAGE_DIRECTORY, installed.directoryName, installed.packageHash);
    const metadata = installedExtensionMetadata(directory, installed);
    expect(metadata).toEqual({ tags, dependencies: input.manifest.dependencies });
    const validate = new Ajv2020({ strict: true }).compile(snapshotSchema);
    const snapshot = { kind: "snapshot", epoch: "a".repeat(32), revision: 1 };
    const published = { ...snapshot, extensions: [{ ...installed, ...metadata }] };
    expect(validate(published)).toBe(true);
    expect(validate({ ...snapshot, extensions: [installed] })).toBe(false);
    expect(validate({ ...snapshot, extensions: [{ ...installed, tags, dependencies: [{ pluginId: installed.extends, version: "^1.0.0" }] }] })).toBe(false);
    expect(() => installedExtensionMetadata(directory, { ...installed, version: "9.0.0" })).toThrow("Extension snapshot descriptor identity mismatch");
    const catalog = { plugins: [], extensions: [], hosts: [], playgrounds: [], moduleUrl: (id: string) => id, extensionModuleUrl: (id: string) => id };
    const extensions = createExtensionSource(catalog, receive => {
      receive(published);
      return () => {};
    });
    const received: unknown[] = [];
    const unsubscribe = extensions.subscribe(event => received.push(event));
    try {
      expect(received).toEqual([{ kind: "snapshot", plugins: [{ pluginId: installed.extensionId, rebuiltAt: installed.installedAt, moduleUrl: installed.moduleUrl }] }]);
      expect(await extensions.list()).toEqual([{ pluginId: installed.extensionId, moduleUrl: installed.moduleUrl, ...metadata }]);
    } finally { unsubscribe(); }
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

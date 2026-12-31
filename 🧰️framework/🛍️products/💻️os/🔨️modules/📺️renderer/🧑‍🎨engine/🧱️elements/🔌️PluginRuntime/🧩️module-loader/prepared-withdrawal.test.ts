/** 🧺️ A group unload withdraws the registrations of exactly the handles it names. */
import { describe, expect, it, vi } from "vitest";
import { ActivationRegistry, type ActivationRegistryOptions } from "@semio-tech/framework";

const host = vi.hoisted(() => ({ registry: null as unknown }));
vi.mock("@semio-tech/framework", async (original) => ({
  ...await original<object>(),
  fetchDescriptorManifest: async (pluginId: string) => ({ pluginId, apps: [] }),
  descriptorPackageAssets: () => [],
  descriptorPackageComponents: () => null,
  descriptorPackageMemory: () => null,
}));
vi.mock("../🛰️runtime-singletons/🟦️.ts", async (original) => ({ ...await original<object>(), getActivationRegistry: () => host.registry, getShardClient: () => ({}) }));

describe("group unload", () => {
  it("withdraws the named handles' registrations in one publication and keeps the others", async () => {
    const registry = new ActivationRegistry({ shardClient: {} as ActivationRegistryOptions["shardClient"], defaultBudget: { fuel: 1, wallMs: 1, memoryBytes: 1, uiNodes: 1, mailboxLen: 1, maxEffects: 1, maxPatchBytes: 1, maxFrames: 1 }, maxResidentActors: 1 });
    host.registry = registry;
    const { capturePreparedPluginModuleBatchV1, preparePluginModule } = await import("./🟦️.ts");
    const first = await preparePluginModule("first", "/plugins/first.js"), second = await preparePluginModule("second", "/plugins/second.js");
    first.publish();
    second.publish();
    capturePreparedPluginModuleBatchV1([], [], [first.handle]).publish();
    expect(registry.manifestFor("first")).toBeUndefined();
    expect(registry.manifestFor("second")).toBeDefined();
    expect(() => capturePreparedPluginModuleBatchV1([], [], [{ ...second.handle }])).toThrow("plugin-publication.unknown-predecessor");
  });
});

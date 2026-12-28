import assert from "node:assert/strict";
import type { validateTrustedPluginModuleIndexV1 } from "@semio-tech/plugin-registry/deployment/schema";
import authoredGroups from "./🔣️.json" with { type: "json" };

type CatalogPlugin = Readonly<{ pluginId: string; componentPackageId: string }>;
type ModuleIndex = ReturnType<typeof validateTrustedPluginModuleIndexV1>;

/** 📋️ Verifies the exact selected modules and the live stdio group membership. */
export function assertLiveStdioCatalogIndexV1(index: ModuleIndex, selection: readonly CatalogPlugin[]): void {
  const expected = selection.map(item => [item.pluginId, item.componentPackageId]).sort();
  assert.deepEqual(index.modules.map(item => [item.pluginId, item.packageId]), expected, "The Hub must expose the exact selected plugin packages");
  const base = index.modules.find(item => item.pluginId === "stdio");
  assert(base, "The Hub must expose the shared stdio base");
  const families = index.modules.filter(item => item.pluginId.startsWith("stdio-"));
  const selectedIds = new Set(selection.map(item => item.pluginId));
  for (const [tag, authored] of Object.entries(authoredGroups)) {
    const expectedMembers = authored.filter(id => selectedIds.has(id)).sort();
    const actualMembers = index.modules.filter(item => item.tags?.includes(tag)).map(item => item.pluginId).sort();
    assert.deepEqual(actualMembers, expectedMembers, "The Hub must expose exact authored membership for " + tag);
  }
  for (const family of families) {
    assert(family.dependencies.some(pin => pin.pluginId === base.pluginId && pin.version === "=" + base.version), family.pluginId + " must pin the live shared stdio base");
  }
}

/** 🧹️ Requires at least one previously served digest to be withdrawn. */
export function retiredCatalogModulesV1<T extends Readonly<{ bundleSha256: string }>>(previous: readonly T[], currentDigests: ReadonlySet<string>): readonly T[] {
  const retired = previous.filter(entry => !currentDigests.has(entry.bundleSha256));
  assert(retired.length > 0, "A live rotation must withdraw at least one retired module digest");
  return retired;
}

import assert from "node:assert/strict";
import type { validateTrustedPluginModuleIndexV1 } from "@semio-tech/plugin-registry/deployment/schema";
import authored from "./🔣️.json" with { type: "json" };

type ModuleIndex = ReturnType<typeof validateTrustedPluginModuleIndexV1>;
export type CatalogGroup = Readonly<{ tag: string; members: readonly string[] }>;

/** 🧩️ Runs the subsets before the shared stdio group so their dependents can retire first. */
export const mountedGroupTags = Object.freeze(authored.map(group => group.tag));

/** 📋️ Extracts exact discovered membership from the verified catalogue. */
export function mountedCatalogGroupsV1(index: Pick<ModuleIndex, "modules">): readonly CatalogGroup[] {
  return authored.map(({ tag, anchor }) => {
    const members = index.modules.filter(entry => entry.tags?.includes(tag)).map(entry => entry.pluginId).sort();
    assert(members.length > 0 && members.length === new Set(members).size, "Missing or duplicate Hub membership for " + tag);
    assert(members.includes(anchor), "Hub group " + tag + " must expose " + anchor);
    return { tag, members };
  });
}

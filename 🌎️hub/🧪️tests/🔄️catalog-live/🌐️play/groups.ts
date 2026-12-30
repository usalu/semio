import assert from "node:assert/strict";
import type { validateTrustedPluginModuleIndexV1 } from "@semio-tech/plugin-registry/deployment/schema";
import authored from "./🔣️.json" with { type: "json" };
import expectedGroups from "../📋️index/🔣️.json" with { type: "json" };

type ModuleIndex = ReturnType<typeof validateTrustedPluginModuleIndexV1>;
export type CatalogGroup = Readonly<{ tag: string; members: readonly string[] }>;

/** 🧩️ Runs the subsets before the shared stdio group so their dependents can retire first. */
export const mountedGroupTags = Object.freeze(authored.map(group => group.tag));

/** 🎯️ Selects authored recipes in their established lifecycle order. */
export function mountedGroupRecipesV1(tags: readonly string[] = mountedGroupTags) {
  const selected = new Set(tags);
  assert(tags.length > 0 && selected.size === tags.length && tags.every(tag => mountedGroupTags.includes(tag)), "Invalid mounted group selection");
  return authored.filter(group => selected.has(group.tag));
}

/** 📋️ Admits catalogue membership only when it matches the authored group roster. */
export function mountedCatalogGroupsV1(index: Pick<ModuleIndex, "modules">, tags: readonly string[] = mountedGroupTags): readonly CatalogGroup[] {
  return mountedGroupRecipesV1(tags).map(({ tag, anchor }) => {
    const members = index.modules.filter(entry => entry.tags?.includes(tag)).map(entry => entry.pluginId).sort();
    const expected = expectedGroups[tag as keyof typeof expectedGroups];
    assert(expected?.includes(anchor), "Authored group " + tag + " must include its anchor " + anchor);
    assert.deepEqual(members, expected.toSorted(), "Hub group " + tag + " differs from the authored membership");
    return { tag, members };
  });
}

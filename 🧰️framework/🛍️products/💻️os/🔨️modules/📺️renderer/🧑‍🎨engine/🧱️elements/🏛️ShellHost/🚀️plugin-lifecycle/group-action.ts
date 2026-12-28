import { requiredDependencies, type PluginRegistryEntry } from "@semio-tech/framework";
import { pluginSuppressionFor } from "./candidate-dependencies.ts";
import { planPluginGroupLoad, planPluginGroupReloadBlocked, planPluginGroupUnload } from "./group-plan.ts";

/** 🗺️ Orders a group change while preserving live editors and explicitly unloaded prerequisites. */
export function planPluginGroupAction(
  action: "load" | "unload" | "reload",
  entries: readonly PluginRegistryEntry[],
  selected: readonly string[],
  active: ReadonlySet<string>,
  protectedIds: ReadonlySet<string>,
  suppressed: ReadonlySet<string>,
) {
  if (action === "unload") {
    const { unload, blocked } = planPluginGroupUnload(entries, selected, active, protectedIds);
    const prerequisites = new Map(unload.map(id => [id, new Array<string>()]));
    for (const entry of entries) {
      if (!prerequisites.has(entry.pluginId)) continue;
      for (const dependency of requiredDependencies(entry)) prerequisites.get(dependency.pluginId)?.push(entry.pluginId);
    }
    return { ids: unload, blocked, prerequisites };
  }
  const retained = new Set(action === "reload" ? planPluginGroupReloadBlocked(entries, selected, active, protectedIds) : []);
  const requested = new Set(selected.filter(id => !retained.has(id)));
  const suppression = pluginSuppressionFor(suppressed, { selectedPluginIds: requested });
  const admission = planPluginGroupLoad(entries, [...requested], active, action === "reload", suppression);
  return { ids: admission.load, blocked: [...retained, ...admission.blocked].sort(), prerequisites: admission.prerequisites };
}

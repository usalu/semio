import type { PluginRegistryEntry } from "@semio-tech/framework";
import type { LoadedProgramState } from "../../🐚️Shell/📦️program-sessions/🟦️.ts";

/** 🧩️ Projects the device's installed programs and retained entries into the group planner. */
export function pluginGroupEntries(catalog: readonly PluginRegistryEntry[], retained: readonly PluginRegistryEntry[], loaded: readonly LoadedProgramState[], moduleUrls: ReadonlyMap<string, string>): PluginRegistryEntry[] {
  const entries = new Map<string, PluginRegistryEntry>();
  for (const entry of [...catalog, ...retained]) entries.set(entry.pluginId, entry);
  for (const program of loaded) {
    if (program.catalogModule !== undefined) continue;
    const pluginId = program.handle.pluginId;
    const prior: PluginRegistryEntry = entries.get(pluginId) ?? { pluginId, moduleUrl: "" };
    const { tags: _priorTags, dependencies: _priorDependencies, ...previous } = prior;
    entries.set(pluginId, {
      ...previous,
      moduleUrl: moduleUrls.get(pluginId) ?? previous.moduleUrl,
      ...(program.manifest.tags === undefined ? {} : { tags: program.manifest.tags }),
      ...(program.manifest.dependencies === undefined ? {} : { dependencies: program.manifest.dependencies }),
    });
  }
  return [...entries.values()];
}

/** 🔎️ Reads the provider’s group entries with cancellation during discovery. */
export async function listGroupEntries(list: () => Promise<readonly PluginRegistryEntry[]>, signal: AbortSignal): Promise<readonly PluginRegistryEntry[]> {
  signal.throwIfAborted();
  let cancel!: () => void;
  const cancelled = new Promise<never>((_, reject) => { cancel = () => reject(signal.reason); });
  signal.addEventListener("abort", cancel, { once: true });
  try {
    const listing = Promise.resolve().then(() => { signal.throwIfAborted(); return list(); });
    const entries = await Promise.race([listing, cancelled]);
    signal.throwIfAborted();
    return entries;
  } finally {
    signal.removeEventListener("abort", cancel);
  }
}

/** 🗂️ Indexes the available plugins by exact ID. */
export async function availableGroupEntries(list: () => Promise<readonly PluginRegistryEntry[]>, signal: AbortSignal): Promise<ReadonlyMap<string, PluginRegistryEntry>> {
  return new Map((await listGroupEntries(list, signal)).map((entry) => [entry.pluginId, entry]));
}

/** 🔀️ Updates retained entries with the metadata actually declared by discovery. */
export function mergeDiscoveredGroupEntries(retained: readonly PluginRegistryEntry[], discovered: readonly PluginRegistryEntry[]): PluginRegistryEntry[] {
  const entries = new Map(retained.map((entry) => [entry.pluginId, entry]));
  for (const entry of discovered) entries.set(entry.pluginId, { ...entries.get(entry.pluginId), ...entry });
  return [...entries.values()];
}

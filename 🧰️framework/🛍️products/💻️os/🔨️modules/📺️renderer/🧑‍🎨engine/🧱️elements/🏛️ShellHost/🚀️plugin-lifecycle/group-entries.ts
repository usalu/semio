import type { PluginRegistryEntry } from "@semio-tech/framework";

type GroupProgram = {
  readonly handle: Pick<PluginRegistryEntry, "pluginId">;
  readonly manifest: Pick<PluginRegistryEntry, "tags" | "dependencies" | "version">;
  readonly catalogModule?: unknown;
};

/** 🪪️ Matches a provider URL and its locally appended numeric build stamp. */
export function sameGroupSourceUrlV1(source: string | undefined, acquired: string | undefined): boolean {
  if (!source || !acquired) return false;
  if (source === acquired) return true;
  if (!acquired.startsWith(source)) return false;
  return (source.includes("?") ? /^&v=[0-9]+$/u : /^\?v=[0-9]+$/u).test(acquired.slice(source.length));
}

/** 🧩️ Projects the device's installed programs and retained entries into the group planner. */
export function pluginGroupEntries(catalog: readonly PluginRegistryEntry[], retained: readonly PluginRegistryEntry[], loaded: readonly GroupProgram[], moduleUrls: ReadonlyMap<string, string>): PluginRegistryEntry[] {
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
      ...(program.manifest.version === undefined ? {} : { version: program.manifest.version }),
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

/** 🔀️ Applies discovery over admitted group metadata. Omitted lists stay only while the source URL is the same; explicit empty lists clear a field. */
export function mergeDiscoveredGroupEntries(retained: readonly PluginRegistryEntry[], discovered: readonly PluginRegistryEntry[]): PluginRegistryEntry[] {
  const entries = new Map(retained.map((entry) => [entry.pluginId, entry]));
  for (const entry of discovered) {
    const prior = entries.get(entry.pluginId);
    const previous = sameGroupSourceUrlV1(entry.moduleUrl, prior?.moduleUrl) ? prior : undefined;
    entries.set(entry.pluginId, {
      ...entry,
      ...(entry.tags === undefined && previous?.tags !== undefined ? { tags: previous.tags } : {}),
      ...(entry.dependencies === undefined && previous?.dependencies !== undefined ? { dependencies: previous.dependencies } : {}),
    });
  }
  return [...entries.values()];
}

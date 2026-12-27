import { DEFAULT_SHARD_BUDGET } from "@semio-tech/framework-actor/shard-runtime";
import type { ShardClient } from "@semio-tech/framework-actor/shard-client";
import type { PluginPackageDescriptor } from "@semio-tech/framework";

let nextProbeId = 1n;

/** 🧪️ Loads and disposes each declared component without mounting an app or registering an activation manifest. */
export async function provePluginComponents(
  shard: Pick<ShardClient, "activate" | "dispose">,
  descriptor: Pick<PluginPackageDescriptor, "components"> & { readonly manifest: Pick<PluginPackageDescriptor["manifest"], "pluginId"> },
  immutableModuleUrl: string,
  signal: AbortSignal,
): Promise<void> {
  const components = descriptor.components?.declarations.map(component => component.id) ?? [null];
  for (const component of components) {
    signal.throwIfAborted();
    const actorId = `${descriptor.manifest.pluginId}#reload-probe-${nextProbeId++}`;
    try {
      await shard.activate(actorId, immutableModuleUrl, [], DEFAULT_SHARD_BUDGET, [], component);
    } finally {
      shard.dispose(actorId);
    }
    signal.throwIfAborted();
  }
}

/** 🪤️ Remembers which plugins lost a live app instance to a wasm trap and restarts their workers on request. */
export type ActorTrapPortsV1 = Readonly<{
  pluginOfActor(actorId: string): string | undefined;
  client(): Readonly<{ shardIndexFor(actorId: string): number | undefined; terminate(index: number, detail?: string): readonly string[]; rebuild(index: number): void }>;
  shardLost(shardIndex: number, actorIds: readonly string[]): void;
}>;

/** 💥️ One plugin whose app instance trapped. */
export type TrappedPluginV1 = Readonly<{ pluginId: string; actorId: string; message: string; live: boolean }>;

/** 🚑️ Trap intake, subscription and the restart that loses the trapped worker on purpose, so the ordinary shard-loss recovery reactivates every instance on it. `restart` answers whether that recovery has a live instance to bring back; an instance that trapped while being created has none and needs a reload. */
export function createActorTrapRegistryV1(ports: ActorTrapPortsV1) {
  const trapped = new Map<string, TrappedPluginV1>(), listeners = new Set<(plugin: TrappedPluginV1) => void>();
  return Object.freeze({
    trapped(actorId: string, message: string): void {
      const hosted = ports.pluginOfActor(actorId), pluginId = hosted ?? /^(.+)#\d+$/.exec(actorId)?.[1];
      if (pluginId === undefined || trapped.has(actorId)) return;
      const plugin = Object.freeze({ pluginId, actorId, message, live: hosted !== undefined });
      trapped.set(actorId, plugin);
      console.error(`PluginRuntime: plugin.actor-trapped — ${pluginId} (${actorId}): ${message}`);
      for (const listener of listeners) listener(plugin);
    },
    subscribe(listener: (plugin: TrappedPluginV1) => void): () => void {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
    restart(pluginId: string): boolean {
      const actors = [...trapped.values()].filter((plugin) => plugin.pluginId === pluginId), recovered = new Set<string>();
      for (const { actorId, message } of actors) {
        trapped.delete(actorId);
        const client = ports.client(), index = client.shardIndexFor(actorId);
        if (index === undefined) continue;
        const lost = client.terminate(index, `plugin.actor-trapped: ${message}`);
        client.rebuild(index);
        ports.shardLost(index, lost);
        for (const actor of lost) recovered.add(actor);
      }
      return actors.length > 0 && actors.every((plugin) => plugin.live && recovered.has(plugin.actorId));
    },
  });
}

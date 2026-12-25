/** 🚦️ Routes a guest that can take no further turn to exactly one of its two answers: a running instance is recovered, a crash while one is being created goes to the crash panel. */
export type DeadActorPortsV1 = Readonly<{
  release(actorId: string): readonly Readonly<{ pluginId: string; instanceId: number; actorId: string }>[];
  recover(actorId: string, message: string, lost: ReturnType<DeadActorPortsV1["release"]>): void;
  creationCrashed(actorId: string, message: string): void;
}>;

/** 🪦️ Returns the router; a trap of a successor created while its plugin is being recovered belongs to that recovery and answers with neither. */
export function createDeadActorRouterV1(ports: DeadActorPortsV1) {
  const recovering = new Set<string>();
  return Object.freeze({
    dead(actorId: string, message: string): void {
      const lost = ports.release(actorId);
      if (lost.length > 0) return ports.recover(actorId, message, lost);
      const pluginId = /^(.+)#\d+$/.exec(actorId)?.[1];
      if (pluginId === undefined || !recovering.has(pluginId)) ports.creationCrashed(actorId, message);
    },
    setRecovering(pluginId: string, value: boolean): void {
      if (value) recovering.add(pluginId);
      else recovering.delete(pluginId);
    },
  });
}

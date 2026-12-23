/** 🪪️ Keeps each program instance under the actor the hub assigned its principal: an instance is opened under one actor for life, so a different actor means a successor instance. */
import type { PluginWasmHandle } from "../../🔌️PluginRuntime/🧷️handle-contract/🟦️.ts";

type ActorInstanceHandleV1 = Pick<PluginWasmHandle, "createApp">;

/** 🗺️ Handle-scoped and weak, so a replaced plugin handle takes its records with it. */
const actors = new WeakMap<object, Map<number, string>>();

/** 🌐️ Both languages of the hub connection notice; neither is a default. */
export const HUB_ACTOR_CONNECTING_LABEL_V1 = { en: "Connecting to the hub…", de: "Verbindung zum Hub wird hergestellt…" } as const;

/** ⏳️ What the user reads while the shown instance is held until the hub names their actor. */
export function hubActorConnectingTextV1(locale: string): string {
  return locale === "de" ? HUB_ACTOR_CONNECTING_LABEL_V1.de : HUB_ACTOR_CONNECTING_LABEL_V1.en;
}

/** 🔎️ The hub actor this instance was opened under, or `undefined` when it was opened under the shell's local actor. */
export function hubActorOfInstanceV1(handle: object, instanceId: number): string | undefined {
  return actors.get(handle)?.get(instanceId);
}

/** 🐣️ Opens one instance under `actor` and records it; without an actor the runtime's own default applies. */
export async function createInstanceUnderActorV1(handle: ActorInstanceHandleV1, appId: string, actor: string | undefined): Promise<number> {
  const instanceId = await handle.createApp(appId, actor);
  if (actor === undefined) return instanceId;
  const instances = actors.get(handle) ?? new Map<number, string>();
  actors.set(handle, instances.set(instanceId, actor));
  return instanceId;
}

/** 🔌️ What one reopening needs from its caller. */
export type HubActorReopeningPortsV1 = Readonly<{
  handle: ActorInstanceHandleV1;
  appId: string;
  instanceId: number;
  current: () => boolean;
  adopt: (instanceId: number) => void;
  publish: () => Promise<void>;
  destroy: (instanceId: number) => Promise<void>;
}>;

/** 🤝️ A successor that is adopted but unpublished; the first of `commit` or `rollback` settles it. */
export type HubActorReopeningV1 = Readonly<{
  commit: () => Promise<void>;
  rollback: () => Promise<void>;
}>;

/** 🔁️ Replaces the instance with one opened under `actor`, or answers `null` when it already runs under it or the opening is stale.
 * `commit` publishes the successor and destroys the predecessor. `rollback` yields one microtask first, so a caller that detaches
 * synchronously after calling it still addresses the successor and is queued ahead of its destruction. */
export async function reopenUnderHubActorV1(ports: HubActorReopeningPortsV1, actor: string): Promise<HubActorReopeningV1 | null> {
  const { handle, appId, instanceId, current, adopt, publish, destroy } = ports;
  if (hubActorOfInstanceV1(handle, instanceId) === actor || !current()) return null;
  const retire = async (retired: number): Promise<void> => {
    actors.get(handle)?.delete(retired);
    await destroy(retired);
  };
  const successor = await createInstanceUnderActorV1(handle, appId, actor);
  if (!current()) {
    await retire(successor);
    return null;
  }
  adopt(successor);
  let settled = false;
  const settle = async (run: () => Promise<void>): Promise<void> => {
    if (settled) return;
    settled = true;
    await run();
  };
  return {
    commit: () => settle(async () => {
      try { await publish(); }
      finally { await retire(instanceId); }
    }),
    rollback: () => settle(async () => {
      await null;
      adopt(instanceId);
      await retire(successor);
    }),
  };
}

/** 🪪️ Instances under the actor a hub assigned: which actor an instance was created under, and the replacement of an instance that was created before the hub named one.
 * @see ./🧪️tests/🟦️.test.ts */
import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";
import type { PluginWasmHandle } from "../../🔌️PluginRuntime/🟦️.tsx";
import { pluginInstanceWasRetiredV1 } from "../../🔌️PluginRuntime/🪦️instance-retirement/🟦️.ts";
import { prepareDocumentSurfaceV1 } from "../🔀️surface-switch/📄️document/🟦️.ts";

type HubActorHandleV1 = Pick<PluginWasmHandle, "pluginId" | "createApp" | "readAppDocumentArchive" | "loadAppDocumentArchive">;

const actors = new WeakMap<object, Map<number, string>>();

/** 🔎️ The hub actor this shell created the instance under; `undefined` for an instance of the plugin's own local actor. */
export function hubActorOfInstanceV1(handle: Pick<HubActorHandleV1, "pluginId">, instanceId: number): string | undefined {
  return actors.get(handle)?.get(instanceId);
}

/** 🌱️ Creates an instance under the hub actor, or under the plugin's own local actor when no hub named one. */
export async function createInstanceUnderActorV1(handle: Pick<HubActorHandleV1, "pluginId" | "createApp">, appId: string, actor: string | undefined): Promise<number> {
  if (actor === undefined) return handle.createApp(appId);
  const instanceId = await handle.createApp(appId, actor), known = actors.get(handle) ?? new Map<number, string>();
  for (const id of known.keys()) if (pluginInstanceWasRetiredV1(handle.pluginId, id)) known.delete(id);
  actors.set(handle, known.set(instanceId, actor));
  return instanceId;
}

/** 🔁️ What the owner of an open document lends to its reopening: `adopt` names the instance the document belongs to, `publish` shows it, `destroy` retires one. */
export interface HubActorReopeningPortV1 {
  readonly handle: HubActorHandleV1;
  readonly appId: string;
  readonly instanceId: number;
  readonly current: () => boolean;
  readonly adopt: (instanceId: number) => void;
  readonly publish: () => Promise<void>;
  readonly destroy: (instanceId: number) => Promise<void>;
}

/** 🤝️ A prepared reopening. The first of the two calls decides: `commit` shows the successor and retires the predecessor, `rollback` gives the document back to the predecessor and retires the successor. */
export interface HubActorReopeningV1 {
  readonly commit: () => Promise<void>;
  readonly rollback: () => Promise<void>;
}

/** 🔁️ Prepares a successor of the instance under the hub actor with the predecessor's document and adopts it; `null` when the instance already belongs to that actor. The predecessor stays alive and shown until `commit`. */
export async function reopenUnderHubActorV1(port: HubActorReopeningPortV1, actor: string): Promise<HubActorReopeningV1 | null> {
  const { handle, instanceId } = port;
  if (hubActorOfInstanceV1(handle, instanceId) === actor) return null;
  const { readAppDocumentArchive, loadAppDocumentArchive } = handle;
  if (!readAppDocumentArchive || !loadAppDocumentArchive) throw new Error("surface-document.archive-port-unavailable");
  const retire = async (id: number): Promise<void> => { if (!pluginInstanceWasRetiredV1(handle.pluginId, id)) await port.destroy(id); };
  const successor = await prepareDocumentSurfaceV1({
    current: port.current,
    capture: () => readAppDocumentArchive(instanceId),
    create: () => createInstanceUnderActorV1(handle, port.appId, actor),
    restore: (id, archive) => loadAppDocumentArchive(id, archive),
    attach: async () => {},
    release: retire,
  });
  port.adopt(successor);
  let settled = false;
  const settle = (): boolean => !settled && (settled = true);
  return {
    commit: async () => {
      if (!settle()) return;
      await port.publish();
      await retire(instanceId);
    },
    rollback: async () => {
      if (!settle()) return;
      port.adopt(instanceId);
      await retire(successor);
    },
  };
}

/** 📣️ The notice while editing waits for the hub to name this person's actor. */
export function hubActorConnectingTextV1(locale: string): string {
  return localizedLabelTextV1({ en: "Connecting to the shared document. Editing continues once it is connected.", de: "Verbindung zum gemeinsamen Dokument wird hergestellt. Danach kann weiter bearbeitet werden." }, locale);
}

/** 🪟️ A spawned program as the space panel lists it. */
export type HubActorSpawnedEntryV1 = Readonly<{ id: string; pluginId: string; appId: string; instanceId: number }>;

/** 🔎️ The spawned program that shows `shown`, when a spawned window and not the published session holds it. */
export function hubActorSpawnedEntryV1<E extends HubActorSpawnedEntryV1>(entries: readonly E[], shown: Omit<HubActorSpawnedEntryV1, "id">): E | undefined {
  return entries.find((entry) => entry.pluginId === shown.pluginId && entry.appId === shown.appId && entry.instanceId === shown.instanceId);
}

/** 🔁️ The panel's spawned programs with `shown` now held by `instanceId`; every other entry is the same object. */
export function rebindSpawnedInstanceV1<E extends HubActorSpawnedEntryV1>(entries: readonly E[], shown: Omit<HubActorSpawnedEntryV1, "id">, instanceId: number): readonly E[] {
  const held = hubActorSpawnedEntryV1(entries, shown);
  return held === undefined ? entries : entries.map((entry) => (entry === held ? { ...entry, instanceId } : entry));
}

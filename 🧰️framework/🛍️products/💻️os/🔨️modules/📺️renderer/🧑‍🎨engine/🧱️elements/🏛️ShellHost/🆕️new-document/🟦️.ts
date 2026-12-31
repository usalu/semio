/** 🆕️ File ▸ New: a new, empty, untitled document of the focused app. The document it replaces stays kept in the local catalogue. */
import type { DocumentArchivePack } from "@semio-tech/framework/wire-contracts";
import { decodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import declared from "./🧫️fixtures/🔣️.json";

/** ⌨️ The browser keeps Ctrl/Cmd+N and Ctrl/Cmd+Shift+N for its own windows, so the chord is Alt+N. */
export const NEW_DOCUMENT_COMMAND_V1 = declared;

/** 📄️ Whether New can be offered for an app: it edits, and its documents can be kept. */
export function offersNewDocumentV1(app: Readonly<{ role?: string; io?: Readonly<{ artifactSchema?: string }> }> | null | undefined): boolean {
  return app?.role === "editor" && Boolean(app.io?.artifactSchema);
}

/** 🪟️ The view state a program that is not shown yet answers an action with: the shell's language and terminology and one window of every kind of the app, the first one current. */
export function newDocumentViewStateV1<T extends object>(spawned: T, windowKinds: readonly Readonly<{ id: string }>[], locale: string, terminology: string) {
  const [first] = windowKinds;
  return { ...spawned, locale, terminology, windowInstances: windowKinds.map((kind) => ({ id: kind.id, windowKindId: kind.id })), windowId: first?.id, activeWindowKindId: first?.id };
}

/** 🫙️ The empty document a program answered the empty-example switch with, `null` when it answered with none. */
export function emptyDocumentArchiveV1(effects: readonly unknown[] | undefined, bytes: (wire: never) => Uint8Array): DocumentArchivePack | null {
  for (const effect of effects ?? []) {
    const load = (effect as { loadDocument?: { pack?: unknown; spr?: unknown } }).loadDocument;
    if (!load?.pack || !load.spr) continue;
    const pack = bytes(load.pack as never);
    const spr = bytes(load.spr as never);
    return spr.length === 0 ? decodeDocumentArchiveBytes(pack) : { parent_pack: Array.from(pack), parent_spr: Array.from(spr), members: [] };
  }
  return null;
}

/** 🔀️ Where New goes. With the browser library and an app that has examples, New is the switch to the empty one: the shown program carries it out, so its own archive, child members included, becomes the new entry,
 * and the switch's order holds (the previous document stored, the new one shown, stored, attached; on a failure the previous one stays). `null` where New takes its own way. */
export async function newDocumentBySwitchV1(ports: Readonly<{ library: boolean; examples: number; switchToEmpty(): Promise<Readonly<{ kind: string }>> }>): Promise<boolean | null> {
  if (!ports.library || ports.examples === 0) return null;
  return (await ports.switchToEmpty()).kind === "applied";
}

/** 🌱️ Creates, empties and keeps the new document; an instance that does not end up shown is retired again. */
export async function createNewDocumentV1(port: Readonly<{
  signal: AbortSignal;
  previousIdentity: string | null;
  create(): Promise<number>;
  empty(instanceId: number): Promise<void>;
  identity(instanceId: number): Promise<string | null>;
  keep(instanceId: number): Promise<boolean>;
  destroy(instanceId: number): Promise<void>;
}>): Promise<boolean> {
  port.signal.throwIfAborted();
  const instanceId = await port.create();
  let shown = false;
  try {
    port.signal.throwIfAborted();
    await port.empty(instanceId);
    port.signal.throwIfAborted();
    const identity = await port.identity(instanceId);
    port.signal.throwIfAborted();
    if (!identity || identity === port.previousIdentity) throw new Error("new-document.identity-invalid");
    shown = await port.keep(instanceId);
    return shown;
  } finally {
    if (!shown) await port.destroy(instanceId);
  }
}

/** 🔙️ The way back of each new instance whose first load has not landed yet: it answers whether the previous document is shown again. */
const fallbacks = new WeakMap<object, Map<number, () => Promise<boolean>>>();

export function rememberNewDocumentFallbackV1(plugin: object, instanceId: number, back: () => Promise<boolean>): void {
  const instances = fallbacks.get(plugin) ?? new Map<number, () => Promise<boolean>>();
  instances.set(instanceId, back);
  fallbacks.set(plugin, instances);
}

export function takeNewDocumentFallbackV1(plugin: object, instanceId: number): (() => Promise<boolean>) | undefined {
  const back = fallbacks.get(plugin)?.get(instanceId);
  fallbacks.get(plugin)?.delete(instanceId);
  return back;
}

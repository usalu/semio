//! 🪟️ One authoritative layout state per live spawned program.

import { dropWindow, type WindowLayoutDropZone, type WindowLayoutNode } from "@semio-tech/ui-layout";
import { parseUserNamedLayout } from "@semio-tech/framework/config/schema";
import { projectSpawnedGuestLayoutV1, spawnedWindowInstanceIdV1, type SpawnedWindowInstanceV1, type SpawnedWindowKindV1 } from "../🟦️.ts";

export type SpawnedWorkspaceBindingV1 = Readonly<{ id: string; pluginId: string; appId: string; instanceId: number }>;
export type SpawnedWorkspaceSlotV1 = Readonly<{ kind: "ephemeral"; slotId: string }>;
export type SpawnedWorkspaceSnapshotV1 = Readonly<{ binding: SpawnedWorkspaceBindingV1; slot: SpawnedWorkspaceSlotV1; generation: number; activeModeId: string; layout: WindowLayoutNode; activeWindowId: string | null; nextWindowOrdinal: number; windows: readonly SpawnedWindowInstanceV1[] }>;

type Entry = { readonly snapshot: SpawnedWorkspaceSnapshotV1; readonly kinds: readonly SpawnedWindowKindV1[] };
const validId = (value: string) => typeof value === "string" && value.length > 0 && value.length <= 256 && !/[\u0000-\u001f\u007f]/u.test(value);
const sameBinding = (a: SpawnedWorkspaceBindingV1, b: SpawnedWorkspaceBindingV1) => a.id === b.id && a.pluginId === b.pluginId && a.appId === b.appId && a.instanceId === b.instanceId;

function validateLayout(ownerId: string, layout: WindowLayoutNode, kinds: readonly SpawnedWindowKindV1[], activeWindowId: string | null) {
  const pending: { node: WindowLayoutNode; depth: number }[] = [{ node: layout, depth: 0 }];
  let count = 0;
  while (pending.length) {
    const { node, depth } = pending.pop()!;
    if (!node || typeof node !== "object" || depth > 64 || ++count > 1024) throw new Error("invalid spawned workspace layout");
    if (node.kind === "window") continue;
    if ((node.kind !== "stack" && node.kind !== "split") || !Array.isArray(node.children)) throw new Error("invalid spawned workspace layout");
    for (const child of node.children) pending.push({ node: child, depth: depth + 1 });
  }
  parseUserNamedLayout({ label: "workspace", layout: { root: layout.kind === "window" ? { kind: "stack", children: [layout] } : layout } });
  const projection = projectSpawnedGuestLayoutV1(layout, kinds);
  if (!projection.ok || projection.windows.some(window => window.id.includes("::") || !validId(spawnedWindowInstanceIdV1(ownerId, window.id))) || (activeWindowId !== null && !projection.windows.some(window => window.id === activeWindowId))) throw new Error("invalid spawned workspace layout");
  return projection.windows;
}

function reserveWindowOrdinals(windows: readonly SpawnedWindowInstanceV1[], start: number): number {
  const next = windows.reduce((ordinal, window) => Math.max(ordinal, Number(/(\d+)$/.exec(window.id)?.[1] ?? 0) + 1), start);
  if (!Number.isSafeInteger(next)) throw new Error("invalid spawned workspace ordinal");
  return next;
}

function freezeDeep<T>(value: T): T {
  if (value && typeof value === "object" && !Object.isFrozen(value)) {
    for (const child of Object.values(value)) freezeDeep(child);
    Object.freeze(value);
  }
  return value;
}

/** 🪟️ Owns one validated guest layout for each live program binding. */
export class SpawnedWorkspaceStoreV1 {
  readonly #entries = new Map<string, Entry>();

  read(binding: SpawnedWorkspaceBindingV1): SpawnedWorkspaceSnapshotV1 | undefined {
    const entry = this.#entries.get(binding.id);
    return entry && sameBinding(entry.snapshot.binding, binding) ? entry.snapshot : undefined;
  }

  seed(binding: SpawnedWorkspaceBindingV1, slot: SpawnedWorkspaceSlotV1, layout: WindowLayoutNode, kinds: readonly SpawnedWindowKindV1[], activeModeId: string, activeWindowId: string | null = null): SpawnedWorkspaceSnapshotV1 {
    const existing = this.read(binding);
    if (existing) return existing;
    if (this.#entries.has(binding.id)) throw new Error("stale spawned workspace owner");
    if (this.#entries.size >= 64) throw new Error("spawned workspace capacity exceeded");
    if (!validId(binding.id) || !validId(binding.pluginId) || !validId(binding.appId) || !Number.isSafeInteger(binding.instanceId) || binding.instanceId < 0 || binding.instanceId > 0xffff_ffff || slot.kind !== "ephemeral" || !validId(slot.slotId) || !validId(activeModeId)) throw new Error("invalid spawned workspace owner");
    const ownedLayout = structuredClone(layout);
    const ownedKinds = freezeDeep(structuredClone(kinds));
    const windows = validateLayout(binding.id, ownedLayout, ownedKinds, activeWindowId);
    const nextWindowOrdinal = reserveWindowOrdinals(windows, 1);
    const snapshot = freezeDeep({ binding: { ...binding }, slot: { ...slot }, generation: 0, activeModeId, layout: ownedLayout, activeWindowId, nextWindowOrdinal, windows });
    this.#entries.set(binding.id, { snapshot, kinds: ownedKinds });
    return snapshot;
  }

  replace(binding: SpawnedWorkspaceBindingV1, expectedGeneration: number, layout: WindowLayoutNode, activeWindowId: string | null, nextWindowOrdinal: number): SpawnedWorkspaceSnapshotV1 {
    const entry = this.#entries.get(binding.id);
    if (!entry || !sameBinding(entry.snapshot.binding, binding) || entry.snapshot.generation !== expectedGeneration || !Number.isSafeInteger(entry.snapshot.generation + 1)) throw new Error("stale spawned workspace owner");
    const ownedLayout = structuredClone(layout);
    const windows = validateLayout(binding.id, ownedLayout, entry.kinds, activeWindowId);
    if (!Number.isSafeInteger(nextWindowOrdinal) || nextWindowOrdinal < entry.snapshot.nextWindowOrdinal) throw new Error("invalid spawned workspace ordinal");
    const snapshot = freezeDeep({ ...entry.snapshot, generation: entry.snapshot.generation + 1, layout: ownedLayout, activeWindowId, nextWindowOrdinal: reserveWindowOrdinals(windows, nextWindowOrdinal), windows });
    this.#entries.set(binding.id, { snapshot, kinds: entry.kinds });
    return snapshot;
  }

  /** 🎭️ Changes mode and layout in one owner generation. */
  changeMode(binding: SpawnedWorkspaceBindingV1, expectedGeneration: number, activeModeId: string, layout: WindowLayoutNode, activeWindowId: string | null): SpawnedWorkspaceSnapshotV1 {
    const entry = this.#entries.get(binding.id);
    if (!entry || !sameBinding(entry.snapshot.binding, binding) || entry.snapshot.generation !== expectedGeneration || !Number.isSafeInteger(entry.snapshot.generation + 1)) throw new Error("stale spawned workspace owner");
    if (!validId(activeModeId)) throw new Error("invalid spawned workspace mode");
    const ownedLayout = structuredClone(layout);
    const windows = validateLayout(binding.id, ownedLayout, entry.kinds, activeWindowId);
    const snapshot = freezeDeep({ ...entry.snapshot, generation: entry.snapshot.generation + 1, activeModeId, layout: ownedLayout, activeWindowId, nextWindowOrdinal: reserveWindowOrdinals(windows, entry.snapshot.nextWindowOrdinal), windows });
    this.#entries.set(binding.id, { snapshot, kinds: entry.kinds });
    return snapshot;
  }

  /** 🎯️ Adds a fresh guest window to the named live workspace generation. */
  dropTemplate(binding: SpawnedWorkspaceBindingV1, generation: number, template: Pick<Extract<WindowLayoutNode, { kind: "window" }>, "windowKindId" | "templateId" | "title">, target: WindowLayoutDropZone): SpawnedWorkspaceSnapshotV1 {
    const workspace = this.read(binding);
    if (!workspace || workspace.generation !== generation) throw new Error("stale spawned workspace owner");
    const instanceId = `${template.windowKindId}-${workspace.nextWindowOrdinal}`;
    const layout = dropWindow(workspace.layout, { ...template, kind: "window", instanceId }, target);
    return this.replace(binding, generation, layout, instanceId, workspace.nextWindowOrdinal + 1);
  }

  /** 🔁️ Hands a program's layout, mode and active window to the instance that replaces the bound one. */
  rekey(binding: SpawnedWorkspaceBindingV1, instanceId: number): boolean {
    const entry = this.#entries.get(binding.id);
    if (!entry || !sameBinding(entry.snapshot.binding, binding)) return false;
    const snapshot = freezeDeep({ ...entry.snapshot, binding: { ...binding, instanceId }, generation: entry.snapshot.generation + 1 });
    this.#entries.set(binding.id, { snapshot, kinds: entry.kinds });
    return true;
  }

  retire(binding: SpawnedWorkspaceBindingV1): boolean {
    const entry = this.#entries.get(binding.id);
    return !!entry && sameBinding(entry.snapshot.binding, binding) && this.#entries.delete(binding.id);
  }
}

export const PENDING_WORLD_MESH = "semioPendingWorldMesh";

export type PendingMeshOwnerV1 = Readonly<{
  shell: object;
  plugin: string;
  app: string;
  instance: number;
  window: string;
  document?: string;
}>;

type Listener = () => void;
type Slot = { value?: { file: File }; listeners: Set<Listener> };
const shells = new WeakMap<object, Map<string, Slot>>();

function ownerSlots({ shell, plugin, app, instance, window, document }: PendingMeshOwnerV1) {
  let slots = shells.get(shell);
  if (!slots) shells.set(shell, slots = new Map());
  const key = JSON.stringify([plugin, app, instance, window, document]);
  const ensure = () => {
    let slot = slots.get(key);
    if (!slot) slots.set(key, slot = { listeners: new Set() });
    return slot;
  };
  return { slots, key, ensure };
}

/** 🪟️ Reads the transient model published for one window on one mounted document. */
export function pendingMeshSlotV1(owner: PendingMeshOwnerV1) {
  const { slots, key, ensure } = ownerSlots(owner);
  return {
    read: () => slots.get(key)?.value?.file ?? null,
    subscribe(listener: Listener) {
      const slot = ensure();
      slot.listeners.add(listener);
      return () => {
        slot.listeners.delete(listener);
        if (!slot.listeners.size && !slot.value) slots.delete(key);
      };
    },
  };
}

/** 🧊️ Publishes a provisional mesh and returns a cleanup scoped to that exact publication. */
export function showPendingMeshV1(owner: PendingMeshOwnerV1, file: File): () => void {
  const { slots, key, ensure } = ownerSlots(owner);
  const slot = ensure();
  const value = { file };
  slot.value = value;
  for (const listener of slot.listeners) listener();
  return () => {
    if (slot.value !== value) return;
    delete slot.value;
    for (const listener of slot.listeners) listener();
    if (!slot.listeners.size && !slot.value) slots.delete(key);
  };
}

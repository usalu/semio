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
type Slot = { value?: { file: File }; listeners: Set<Listener>; notification?: object };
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
  const removeIfEmpty = (slot: Slot) => {
    if (!slot.listeners.size && !slot.value && slots.get(key) === slot) slots.delete(key);
  };
  return { slots, key, ensure, removeIfEmpty };
}

function notify(slot: Slot) {
  const notification = slot.notification = {};
  for (const listener of [...slot.listeners]) {
    if (slot.notification !== notification) return;
    if (!slot.listeners.has(listener)) continue;
    try { listener(); } catch (error) { console.warn("[os-shell] pending mesh observer failed", error); }
  }
}

/** 🪟️ Reads the transient model published for one window on one mounted document. */
export function pendingMeshSlotV1(owner: PendingMeshOwnerV1) {
  const { slots, key, ensure, removeIfEmpty } = ownerSlots(owner);
  return {
    read: () => slots.get(key)?.value?.file ?? null,
    subscribe(listener: Listener) {
      const slot = ensure();
      const subscription = () => listener();
      slot.listeners.add(subscription);
      return () => {
        if (slot.listeners.delete(subscription)) removeIfEmpty(slot);
      };
    },
  };
}

/** 🧊️ Publishes a provisional mesh and returns a cleanup scoped to that exact publication. */
export function showPendingMeshV1(owner: PendingMeshOwnerV1, file: File): () => void {
  const { ensure, removeIfEmpty } = ownerSlots(owner);
  const slot = ensure();
  const value = { file };
  slot.value = value;
  notify(slot);
  return () => {
    if (slot.value !== value) return;
    delete slot.value;
    notify(slot);
    removeIfEmpty(slot);
  };
}

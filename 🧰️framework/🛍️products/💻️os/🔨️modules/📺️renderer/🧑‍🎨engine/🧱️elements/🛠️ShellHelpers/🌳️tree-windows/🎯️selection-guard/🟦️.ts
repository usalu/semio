import type { LocalDocumentOwnerV1 } from "../../../🗣️Interpreter/🧭️local-document-owner/🟦️.ts";

type Pending = { generation: number; target: string; afterRevision: number };
type State = { generation: number; revision: number; target: string | null; pending: Pending | null; listeners: Set<() => void> };
const states = new WeakMap<LocalDocumentOwnerV1, State>();
function state(owner: LocalDocumentOwnerV1): State {
  let value = states.get(owner);
  if (!value) {
    value = { generation: 0, revision: -1, target: null, pending: null, listeners: new Set() };
    states.set(owner, value);
    const captured = value;
    owner.subscribeRetirement(() => {
      captured.pending = null;
      for (const listener of captured.listeners) listener();
      captured.listeners.clear();
      states.delete(owner);
    });
  }
  return value;
}
function notify(value: State): void { for (const listener of value.listeners) listener(); }
export function subscribeSelectionGuardV1(owner: LocalDocumentOwnerV1, listener: () => void): () => void {
  const value = state(owner);
  value.listeners.add(listener);
  return () => { value.listeners.delete(listener); };
}
export function beginSelectionGuardV1(owner: LocalDocumentOwnerV1, target: string): number {
  const value = state(owner);
  const generation = ++value.generation;
  if (!value.pending && value.target === target) return generation;
  value.pending = { generation, target, afterRevision: value.revision };
  notify(value);
  return generation;
}
export function cancelSelectionGuardV1(owner: LocalDocumentOwnerV1, generation: number): void {
  const value = state(owner);
  if (value.pending?.generation !== generation) return;
  value.pending = null;
  notify(value);
}
export function observeInspectorRevisionV1(owner: LocalDocumentOwnerV1, revision: number, target: string | null): void {
  const value = state(owner);
  if (revision >= value.revision) { value.revision = revision; value.target = target; }
}
export function ownerSelectionBlockedV1(owner: LocalDocumentOwnerV1, _revision: number, _target: string | null): boolean {
  return owner.active && state(owner).pending !== null;
}
export function acknowledgeInspectorV1(owner: LocalDocumentOwnerV1, revision: number, target: string | null): void {
  const value = state(owner);
  if (!value.pending || revision <= value.pending.afterRevision || target !== value.pending.target) return;
  value.pending = null;
  notify(value);
}

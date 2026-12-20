/** 🧷️ Retains only actions admitted for the exact verified child and Picker capability. */
export type PickerIssuedAction = Readonly<{ activationGeneration: bigint; sequence: number; instanceId: number; documentId: string; surfaceId: string; appId: string; windowKindId: string; windowId: string; actionId: string }>;
type Current = Readonly<{ child: object | null; activationGeneration: bigint; closed: boolean }>;
export class PickerActionRegistry {
  private readonly actions = new Map<number, Readonly<{ child: object; action: PickerIssuedAction }>>();
  private readonly current: () => Current;
  private readonly authorized: (child: object, action: PickerIssuedAction) => boolean;
  private readonly capacity: number;
  constructor(current: () => Current, authorized: (child: object, action: PickerIssuedAction) => boolean, capacity = 64) {
    if (!Number.isSafeInteger(capacity) || capacity < 1) throw new Error("picker-action.invalid-capacity");
    this.current = current; this.authorized = authorized; this.capacity = capacity;
  }
  issue(child: object, action: PickerIssuedAction): void {
    const active = this.current();
    if (active.closed || active.child !== child || active.activationGeneration !== action.activationGeneration || !Number.isSafeInteger(action.sequence) || action.sequence < 1 || !Number.isSafeInteger(action.instanceId) || action.instanceId < 0 || !action.documentId || !action.surfaceId || !action.appId || !action.windowKindId || !action.windowId || !action.actionId || !this.authorized(child, action)) throw new Error("picker-action.owner-mismatch");
    if (this.actions.has(action.sequence)) throw new Error("picker-action.duplicate");
    if (this.actions.size >= this.capacity) this.actions.delete(this.actions.keys().next().value!);
    this.actions.set(action.sequence, { child, action: Object.freeze({ ...action }) });
  }
  lookup(child: object, activationGeneration: bigint, sequence: bigint): PickerIssuedAction | null {
    const active = this.current();
    if (active.closed || active.child !== child || active.activationGeneration !== activationGeneration || sequence < 1n || sequence > BigInt(Number.MAX_SAFE_INTEGER)) return null;
    const entry = this.actions.get(Number(sequence));
    return entry && entry.child === child && entry.action.activationGeneration === activationGeneration && this.authorized(child, entry.action) ? entry.action : null;
  }
  hasPending(child:object): boolean { const active=this.current(); return !active.closed && active.child===child && [...this.actions.values()].some(entry=>entry.child===child && entry.action.activationGeneration===active.activationGeneration && this.authorized(child,entry.action)); }
  acknowledge(child: object, activationGeneration: bigint, sequence: bigint): PickerIssuedAction | null {
    const action = this.lookup(child, activationGeneration, sequence);
    if (action) this.actions.delete(action.sequence);
    return action;
  }
  revoke(child: object, sequence: number): void { if (this.actions.get(sequence)?.child === child) this.actions.delete(sequence); }
  retire(): void { this.actions.clear(); }
}

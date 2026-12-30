/** 🧵️ Local inventory for admitted operations whose owners remain live. */
export interface OperationTaskV1 { readonly id: string; readonly title: string; readonly actionId?: string; readonly owner: string; readonly startedAtMs: number; readonly cancelling: boolean }
type Entry = { readonly scope: object; row: OperationTaskV1; readonly current: () => boolean; readonly cancel: () => Promise<{ readonly kind: string }>; timer: ReturnType<typeof setTimeout> | null; visible: boolean; readonly onEnd?: () => void };
const entries = new Map<string, Entry>();
const listeners = new Set<() => void>();
let sequence = 0;
let snapshot: readonly OperationTaskV1[] = [];
const scopedSnapshots = new WeakMap<object, readonly OperationTaskV1[]>();
function publish(scope: object): void { snapshot = [...entries.values()].filter(entry => entry.visible).map(entry => entry.row); scopedSnapshots.set(scope, [...entries.values()].filter(entry => entry.visible && entry.scope === scope).map(entry => entry.row)); for (const listener of [...listeners]) listener(); }
function end(id: string, entry: Entry): void { if (entries.get(id) !== entry) return; if (entry.timer !== null) clearTimeout(entry.timer); entries.delete(id); entry.onEnd?.(); if (entry.visible) publish(entry.scope); }
/** 🕰️ Delays display for short work while retaining ownership until completion or retirement. */
export function beginOperationTaskV1(input: { readonly scope: object; readonly title: string; readonly actionId?: string; readonly owner: string; readonly current: () => boolean; readonly cancel: () => Promise<{ readonly kind: string }>; readonly revealMs?: number; readonly onEnd?: () => void }): { readonly id: string; readonly cancel: () => void; readonly end: () => void } {
  const id = "operation:" + ++sequence;
  const entry: Entry = { scope: input.scope, row: { id, title: input.title, ...(input.actionId === undefined ? {} : { actionId: input.actionId }), owner: input.owner, startedAtMs: Date.now(), cancelling: false }, current: input.current, cancel: input.cancel, timer: null, visible: false, onEnd: input.onEnd };
  entries.set(id, entry);
  const check = () => { if (!entry.current()) { end(id, entry); return; } if (!entry.visible) { entry.visible = true; publish(entry.scope); } entry.timer = setTimeout(check, 1000); };
  entry.timer = setTimeout(check, input.revealMs ?? 300);
  return { id, cancel: () => { requestCancellation(id, entry); }, end: () => end(id, entry) };
}
function requestCancellation(id: string, entry: Entry): boolean {
  if (entries.get(id) !== entry || entry.row.cancelling) return false;
  if (!entry.current()) { end(id, entry); return false; }
  entry.row = { ...entry.row, cancelling: true }; publish(entry.scope);
  const retry = () => { if (entries.get(id) !== entry) return; entry.row = { ...entry.row, cancelling: false }; publish(entry.scope); };
  try { void entry.cancel().then(result => { if (result.kind !== "applied") retry(); }, retry); } catch { retry(); }
  return true;
}
/** 🛑️ Requests cancellation once; only the real terminal or owner retirement removes the row. */
export function cancelOperationTaskV1(id: string): boolean {
  const entry = entries.get(id);
  return entry !== undefined && entry.visible && requestCancellation(id, entry);
}
/** 🔒️ Cancels only a visible task issued to this shell owner. */
export function cancelScopedOperationTaskV1(scope: object, id: string): boolean {
  const entry = entries.get(id);
  return entry !== undefined && entry.scope === scope && entry.visible && requestCancellation(id, entry);
}
/** 🪟️ Stable task rows belonging to the exact shell owner. */
export function scopedOperationTasksSnapshotV1(scope: object): readonly OperationTaskV1[] {
  let rows = scopedSnapshots.get(scope);
  if (rows === undefined) { rows = [...entries.values()].filter(entry => entry.visible && entry.scope === scope).map(entry => entry.row); scopedSnapshots.set(scope, rows); }
  return rows;
}
/** 📸️ Stable published operation rows. */
export function operationTasksSnapshotV1(): readonly OperationTaskV1[] { return snapshot; }
/** 📷️ The shown file imports, which the window reports next to its content and not only in the task list. */
export function importOperationTasksV1(rows: readonly OperationTaskV1[]): readonly OperationTaskV1[] { return rows.filter(row => /(?:^|[.:/])import(?:[A-Z]|$)/.test(row.actionId ?? "")); }
/** 👂️ Subscribes to operation inventory changes. */
export function subscribeOperationTasksV1(listener: () => void): () => void { listeners.add(listener); return () => listeners.delete(listener); }

/** 🏁️ Owns an admitted operation until its exact completion or owner retirement. */
export function beginDispatchedOperationTaskV1(input: { readonly scope: object; readonly title: string; readonly actionId?: string; readonly owner: string; readonly instanceId: number; readonly current: () => boolean; readonly signal?: AbortSignal; readonly subscribe: (listener: (event: { instanceId: number; operation: bigint }) => void) => () => void; readonly subscribeTerminal?: (listener: (event: { receiver: number; operation: bigint; generation: bigint; payloadLength?: number }) => void) => () => void; readonly revealMs?: number }) {
  let operation: bigint | undefined, generation: bigint | undefined, task: ReturnType<typeof beginOperationTaskV1> | undefined, ended = false;
  const early: { operation: bigint; generation?: bigint }[] = [];
  let disposeCompletion = () => {}, disposeTerminal = () => {};
  const abort = () => { if (!ended) task?.cancel(); };
  const finish = () => { if (ended) return; ended = true; input.signal?.removeEventListener("abort", abort); disposeCompletion(); disposeTerminal(); task?.end(); };
  const receive = (id: bigint, gen?: bigint) => {
    if (ended) return;
    if (operation === undefined) { early.push({ operation: id, generation: gen }); if (early.length > 64) early.shift(); return; }
    if (operation === id && (gen === undefined || gen === generation)) finish();
  };
  disposeCompletion = input.subscribe(event => { if (event.instanceId === input.instanceId) receive(event.operation); });
  try { disposeTerminal = input.subscribeTerminal?.(event => { if (event.receiver === input.instanceId) receive(event.operation, event.generation); }) ?? (() => {}); }
  catch (error) { finish(); throw error; }
  if (!input.signal?.aborted) input.signal?.addEventListener("abort", abort, { once: true });
  return {
    admit(id: bigint, cancel: () => Promise<{ readonly kind: string }>, gen?: bigint, revealMs: number | undefined = input.revealMs) {
      if (ended) return;
      operation = id; generation = gen;
      if (!input.current() || early.some(event => event.operation === id && (event.generation === undefined || event.generation === gen))) { finish(); return; }
      task = beginOperationTaskV1({ scope: input.scope, title: input.title, actionId: input.actionId, owner: input.owner, current: input.current, cancel, revealMs, onEnd: finish });
      if (input.signal?.aborted) task.cancel();
    },
    /** 🛑️ Cancels the admitted operation, shown or not; without one nothing happens. */
    cancel() { if (!ended) task?.cancel(); },
    settle(value: unknown) { if (value !== null) finish(); },
    end: finish,
  };
}

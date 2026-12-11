/** 🧵️ Local inventory for admitted operations whose owners remain live. */
export interface OperationTaskV1 { readonly id: string; readonly title: string; readonly owner: string; readonly startedAtMs: number; readonly cancelling: boolean }
type Entry = { row: OperationTaskV1; readonly current: () => boolean; readonly cancel: () => Promise<{ readonly kind: string }>; timer: ReturnType<typeof setTimeout> | null; visible: boolean };
const entries = new Map<string, Entry>();
const listeners = new Set<() => void>();
let sequence = 0;
let snapshot: readonly OperationTaskV1[] = [];
function publish(): void { snapshot = [...entries.values()].filter(entry => entry.visible).map(entry => entry.row); for (const listener of [...listeners]) listener(); }
function end(id: string, entry: Entry): void { if (entries.get(id) !== entry) return; if (entry.timer !== null) clearTimeout(entry.timer); entries.delete(id); if (entry.visible) publish(); }
/** 🕰️ Delays display for short work while retaining ownership until completion or retirement. */
export function beginOperationTaskV1(input: { readonly title: string; readonly owner: string; readonly current: () => boolean; readonly cancel: () => Promise<{ readonly kind: string }>; readonly revealMs?: number }): { readonly id: string; readonly end: () => void } {
  const id = "operation:" + ++sequence;
  const entry: Entry = { row: { id, title: input.title, owner: input.owner, startedAtMs: Date.now(), cancelling: false }, current: input.current, cancel: input.cancel, timer: null, visible: false };
  entries.set(id, entry);
  const check = () => { if (!entry.current()) { end(id, entry); return; } if (!entry.visible) { entry.visible = true; publish(); } entry.timer = setTimeout(check, 1000); };
  entry.timer = setTimeout(check, input.revealMs ?? 300);
  return { id, end: () => end(id, entry) };
}
/** 🛑️ Requests cancellation once; only the real terminal or owner retirement removes the row. */
export function cancelOperationTaskV1(id: string): boolean {
  const entry = entries.get(id);
  if (!entry || !entry.visible || entry.row.cancelling) return false;
  if (!entry.current()) { end(id, entry); return false; }
  entry.row = { ...entry.row, cancelling: true }; publish();
  const retry = () => { if (entries.get(id) !== entry) return; entry.row = { ...entry.row, cancelling: false }; publish(); };
  try { void entry.cancel().then(result => { if (result.kind !== "applied") retry(); }, retry); } catch { retry(); }
  return true;
}
/** 📸️ Stable published operation rows. */
export function operationTasksSnapshotV1(): readonly OperationTaskV1[] { return snapshot; }
/** 👂️ Subscribes to operation inventory changes. */
export function subscribeOperationTasksV1(listener: () => void): () => void { listeners.add(listener); return () => listeners.delete(listener); }

import type { FilePreparationProgressV1 } from "../../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";

/** 📥️ A view of the existing transfer owner while selected bytes are being prepared. */
export interface FileIntakeRowV1 { readonly id: number; readonly title: string; readonly phase: "reading" | "discovering" | FilePreparationProgressV1["phase"]; readonly completed: number; readonly total: number | null; readonly cancelling: boolean }
type Entry = { row: FileIntakeRowV1; readonly cancel: () => void };
type Store = { readonly entries: Map<number, Entry>; readonly listeners: Set<() => void>; snapshot: readonly FileIntakeRowV1[] };
const stores = new WeakMap<object, Store>();
let sequence = 0;
function store(owner: object): Store { let result = stores.get(owner); if (!result) { result = { entries: new Map(), listeners: new Set(), snapshot: [] }; stores.set(owner, result); } return result; }
function publish(state: Store): void { state.snapshot = [...state.entries.values()].map(entry => entry.row); for (const listener of [...state.listeners]) listener(); }
export function fileIntakeSnapshotV1(owner: object): readonly FileIntakeRowV1[] { return store(owner).snapshot; }
export function subscribeFileIntakeV1(owner: object, listener: () => void): () => void { const state = store(owner); state.listeners.add(listener); return () => state.listeners.delete(listener); }
export function cancelFileIntakeV1(owner: object, id: number): boolean {
  const entry = store(owner).entries.get(id);
  if (!entry || entry.row.cancelling) return false;
  entry.cancel();
  return true;
}
/** 🧵️ Mirrors the same task's signal and cancellation only until its selected-byte read settles. */
export async function trackFileIntakeV1<T>(
  shell: object,
  owner: { readonly title: string; readonly signal: AbortSignal; readonly cancel: () => void; readonly phase?: "discovering" },
  read: (progress: (completed: number, total: number | null) => void, preparation: (phase: FilePreparationProgressV1) => void) => Promise<T>,
): Promise<T> {
  const state = store(shell);
  const id = ++sequence;
  const initialPhase = owner.phase ?? "reading";
  const entry: Entry = { row: { id, title: owner.title, phase: initialPhase, completed: 0, total: null, cancelling: owner.signal.aborted }, cancel: owner.cancel };
  state.entries.set(id, entry);
  const abort = () => { entry.row = { ...entry.row, cancelling: true }; publish(state); };
  owner.signal.addEventListener("abort", abort, { once: true });
  publish(state);
  const update = (phase: FileIntakeRowV1["phase"], completed: number, total: number | null): void => {
    if (!state.entries.has(id) || entry.row.cancelling) return;
    if (entry.row.phase === phase && entry.row.completed === completed && entry.row.total === total) return;
    entry.row = { ...entry.row, phase, completed, total };
    publish(state);
  };
  try {
    return await read(
      (completed, total) => update(initialPhase, completed, total),
      (progress) => progress.phase === "preparing" ? update("preparing", 0, null) : update("encoding", progress.completed, progress.total),
    );
  }
  finally { owner.signal.removeEventListener("abort", abort); state.entries.delete(id); publish(state); }
}

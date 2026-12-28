/** 🏁️ Operation-settle slot and watchdog constants, the uncommitted-edit count, started typed operations and typed-operation cancellation.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | ShellHost}, which re-exports every public name below so import specifiers stay unchanged.
 */

import { shellDialogSessionIsCurrentV1, type ShellDialogSessionV1 } from "../🗨️dialog-origin/🟦️.ts";
import { type ShellInputActionV1 } from "../🎯️input-ledger/🟦️.ts";
import { type ShellHistoryProjectionV1 } from "../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";

//#region FrameworkOsShell
//#region 🏁️OperationSettle
/** 🏁️ Concurrent `onAction` callers that may wait on a typed operation's terminal completion at once.
 * Sized for a live desktop session (a few background tick loops plus whatever the user is driving) —
 * a caller past the ceiling settles immediately rather than growing an unbounded map. */
export const OPERATION_SETTLE_WAITER_SLOTS = 32;
/** 🏁️ Completions remembered for a waiter that has not registered yet — the admitting reply and the
 * `OperationCompleted` frame race, and the completion can win. Older ids fall off the ring. */
export const OPERATION_SETTLE_RING_SLOTS = 64;
/** 🏁️ Ceiling on how long an `onAction` promise may wait for a completion frame that never arrives (a
 * faulted worker, a torn-down instance). Past it the caller resumes: a background tick loop must be
 * able to recover from a lost frame, never wedge on one. */
export const OPERATION_SETTLE_WATCHDOG_MS = 30_000;

const operationStallWatchers = new Map<string | object, Set<Readonly<{ operation: bigint; rearm: () => void }>>>();

/** 🚶️ Restarts the wait of every operation admitted after `operation` in the same lane: the queue ahead of them moved. */
export function operationProgressedV1(lane: string | object, operation: bigint): void {
  for (const watcher of operationStallWatchers.get(lane) ?? []) if (watcher.operation > operation) watcher.rearm();
}

/** ⏳️ Calls `stalled` once [`OPERATION_SETTLE_WATCHDOG_MS`] passed in which nothing admitted before `operation` completed, so
 * input queued behind slower work waits for its turn instead of being reported unconfirmed. Answers the stop. */
export function watchOperationStallV1(lane: string | object, operation: bigint, stalled: () => void): () => void {
  const watchers = operationStallWatchers.get(lane) ?? new Set();
  operationStallWatchers.set(lane, watchers);
  let timer: ReturnType<typeof setTimeout> | undefined;
  const watcher = {
    operation,
    rearm: (): void => {
      clearTimeout(timer);
      timer = setTimeout(stalled, OPERATION_SETTLE_WATCHDOG_MS);
    },
  };
  watchers.add(watcher);
  watcher.rearm();
  return () => {
    clearTimeout(timer);
    watchers.delete(watcher);
    if (watchers.size === 0 && operationStallWatchers.get(lane) === watchers) operationStallWatchers.delete(lane);
  };
}

/** 📌️ Uncommitted-since-last-checkpoint count, derived purely from a projection's entries (no new wire field): every applied
 * `mutation`-kind entry counts, reset to 0 the moment a `commitCheckpoint` (`kind: "history"`) entry is seen — mirrors
 * `store::uncommitted_edit_ids`'s own "since the last Change" semantics closely enough for an auto-checkin heuristic
 * (undo/redo of an already-committed edit is the one case this under/over-counts by one entry). */
export function shellUncommittedEditCountV1(entries: ShellHistoryProjectionV1["entries"]): number {
  let pending = 0;
  for (const entry of Object.values(entries).sort((left, right) => left.seq - right.seq)) {
    if (entry.kind === "history" && entry.actionId === "commitCheckpoint") pending = 0;
    else if (entry.kind === "mutation" && entry.applied !== false) pending += 1;
  }
  return pending;
}

/** 🏁️ The typed-operation id an admitting `InvocationResult` started, or `undefined` when the action
 * started none. `dispatch_typed_command_inner` (`🔌️plugin/🦀️.rs`) answers a started operation with
 * `output = { operationId, generation }`, both decimal STRINGS; `OperationCompletionV1.operation` is
 * the same id as an exact u64 bigint, so this is where the two representations meet. */
export type StartedTypedOperationV1 = Readonly<{ operationId: string; generation: string; operation: bigint; generationValue: bigint }>;

/** 🎯️ Parses both exact u64 authorities from one typed-operation admission. */
export function startedTypedOperationV1(output: unknown): StartedTypedOperationV1 | undefined {
  if (typeof output !== "object" || output === null) return undefined;
  const row = output as { readonly operationId?: unknown; readonly generation?: unknown };
  const exact = (value: unknown): bigint | undefined => {
    if (typeof value !== "string" || !/^(0|[1-9][0-9]*)$/u.test(value)) return undefined;
    const number = BigInt(value);
    return number <= 0xffff_ffff_ffff_ffffn ? number : undefined;
  };
  const operation = exact(row.operationId);
  const generationValue = exact(row.generation);
  return operation === undefined || generationValue === undefined ? undefined : { operationId: row.operationId as string, generation: row.generation as string, operation, generationValue };
}

const CANCEL_TYPED_OPERATION_ACTION_ID_V1 = "cancelTypedOperation";
const exactU64HexV1 = (value: bigint): string => value.toString(16).padStart(16, "0");
/** 🌱️ Whether a fault no awaiting call received only says that the program's own background work was overtaken by a newer
 * document: it was cancelled unapplied and the program asks again for the new revision, while a command a person gave is
 * rerun by its own dispatch. Such work is logged and never told as a problem. */
export function backgroundWorkOvertakenV1(code: string): boolean {
  return code === "interactive-job.stale";
}

/** 🔁️ How often a command is given again after newer documents overtook it. */
export const OVERTAKEN_RETRY_LIMIT_V1 = 8;

/** 🪝️ Runs a program's follow-up action as work of its instance until its operation has ended, and again when a newer document overtook it. */
export async function runFollowUpUntilSettledV1(begin: () => () => void, dispatch: () => Promise<bigint | undefined>, settle: (operation: bigint) => Promise<Readonly<{ fault?: Readonly<{ fault: Readonly<{ code: string }> }> }> | null>): Promise<void> {
  const release = begin();
  try {
    for (let attempt = 0; attempt <= OVERTAKEN_RETRY_LIMIT_V1; attempt += 1) {
      const operation = await dispatch();
      const code = operation === undefined ? undefined : (await settle(operation))?.fault?.fault.code;
      if (code === undefined || !backgroundWorkOvertakenV1(code)) return;
    }
  } finally {
    release();
  }
}

export const OPERATION_ALREADY_FINISHED_CODE_V1 = "interactive-job.cancellation-already-finished";

export type DocumentLoadOperationV1 = Readonly<{ instanceId: number; operation: bigint; generation: bigint }>;
type DocumentLoadCancellationV1 = "cancelled" | "committed";
type ActiveOperationDocumentLoadV1 = Readonly<{ current: () => boolean; abort: AbortController; settled: Promise<boolean>; settle: (applied: boolean) => void }>;
/** 📊️ What one running operation document load shows: its owner, label, byte progress and whether it is stopping. */
export type OperationDocumentLoadRowV1 = Readonly<{ pluginId: string; operation: DocumentLoadOperationV1; label: string; completed: number; total: number | null; cancelling: boolean }>;
type OperationDocumentLoadDecisionV1 = Readonly<{ current: () => boolean; kind: "cancel-requested" | "committed" }>;

/** 🎟️ Reads the exact operation and generation carried by a cancellation binding. */
export function operationDocumentCancellationTargetV1(action: ShellInputActionV1, instanceId: number): DocumentLoadOperationV1 | undefined {
  if (action.action !== CANCEL_TYPED_OPERATION_ACTION_ID_V1 || action.commandAddress !== undefined || action.args === null || typeof action.args !== "object" || Array.isArray(action.args)) return undefined;
  const { operationId, generation, windowId: _windowId, ...other } = action.args as Record<string, unknown>;
  if (Object.keys(other).length !== 0) return undefined;
  const exactHex = /^[0-9a-f]{16}$/u;
  if (typeof operationId !== "string" || typeof generation !== "string" || !exactHex.test(operationId) || !exactHex.test(generation)) return undefined;
  return { instanceId, operation: BigInt(`0x${operationId}`), generation: BigInt(`0x${generation}`) };
}

/** 🧾️ Tracks cancellable archive loads and bounded exact commit receipts while each effect owner remains live. */
export function createOperationDocumentLoadsV1(activeCapacity = OPERATION_SETTLE_WAITER_SLOTS, receiptCapacity = OPERATION_SETTLE_RING_SLOTS) {
  const active = new Map<string, ActiveOperationDocumentLoadV1>();
  const decisions = new Map<string, OperationDocumentLoadDecisionV1>();
  const keyOf = (pluginId: string, operation: DocumentLoadOperationV1) => JSON.stringify([pluginId, operation.instanceId, String(operation.operation), String(operation.generation)]);
  const listeners = new Set<() => void>();
  const rows = new Map<string, OperationDocumentLoadRowV1>();
  let visible: readonly OperationDocumentLoadRowV1[] = [];
  const publish = () => {
    visible = [...rows.values()];
    for (const listener of listeners) listener();
  };
  const update = (key: string, change: Partial<OperationDocumentLoadRowV1>) => {
    const row = rows.get(key);
    if (!row || Object.entries(change).every(([field, value]) => row[field as keyof OperationDocumentLoadRowV1] === value)) return;
    rows.set(key, { ...row, ...change });
    publish();
  };
  const remember = (key: string, decision: OperationDocumentLoadDecisionV1) => {
    decisions.set(key, decision);
    if (decisions.size > receiptCapacity) decisions.delete(decisions.keys().next().value!);
  };
  return {
    subscribe(listener: () => void): () => void {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
    snapshot: (): readonly OperationDocumentLoadRowV1[] => visible,
    begin(pluginId: string, operation: DocumentLoadOperationV1, current: () => boolean, label: string = pluginId) {
      const key = keyOf(pluginId, operation);
      const previous = decisions.get(key);
      if (!current() || active.size >= activeCapacity || active.has(key) || (previous?.kind === "committed" && previous.current())) return undefined;
      decisions.delete(key);
      const abort = new AbortController();
      if (previous?.kind === "cancel-requested" && previous.current()) abort.abort();
      const outcome = Promise.withResolvers<boolean>();
      const load = { current, abort, settled: outcome.promise, settle: outcome.resolve };
      active.set(key, load);
      rows.set(key, { pluginId, operation, label, completed: 0, total: null, cancelling: abort.signal.aborted });
      publish();
      return {
        signal: abort.signal,
        progress(completed: number, total: number | null) {
          if (active.get(key) === load) update(key, { completed, total });
        },
        markCancelling() {
          if (active.get(key) === load) update(key, { cancelling: true });
        },
        finish(applied: boolean) {
          if (active.get(key) !== load) return;
          active.delete(key);
          const succeeded = applied && current();
          if (succeeded) remember(key, { current, kind: "committed" });
          rows.delete(key);
          publish();
          outcome.resolve(succeeded);
        },
      };
    },
    /** 🪦️ Ends every load of an instance that is gone, whether or not its owner ever answers. */
    retire(pluginId: string, instanceId: number): void {
      for (const [key, row] of [...rows]) {
        if (row.pluginId !== pluginId || row.operation.instanceId !== instanceId) continue;
        const load = active.get(key);
        active.delete(key);
        rows.delete(key);
        load?.abort.abort();
        load?.settle(false);
        publish();
      }
    },
    async cancel(pluginId: string, operation: DocumentLoadOperationV1, current?: () => boolean): Promise<DocumentLoadCancellationV1 | undefined> {
      if (current?.() === false) return undefined;
      const key = keyOf(pluginId, operation);
      const load = active.get(key);
      if (load?.current()) {
        load.abort.abort();
        update(key, { cancelling: true });
        const applied = await load.settled;
        return load.current() ? (applied ? "committed" : "cancelled") : undefined;
      }
      const previous = decisions.get(key);
      if (previous?.kind === "committed" && previous.current()) return "committed";
      if (current !== undefined) remember(key, { current, kind: "cancel-requested" });
      return undefined;
    },
  };
}

/** ⏹️ Builds the framework cancellation gesture with the original controller, provenance and exact operation authority. */
export function typedOperationCancellationActionV1(origin: ShellInputActionV1, operation: StartedTypedOperationV1): ShellInputActionV1 {
  const { commandAddress, ...action } = origin;
  return { ...action, action: CANCEL_TYPED_OPERATION_ACTION_ID_V1, args: { operationId: exactU64HexV1(operation.operation), generation: exactU64HexV1(operation.generationValue) } };
}

/** 🔒️ Refuses a coincident operation id after its admitting program or document owner retired. */
export function typedOperationCancellationOwnerIsCurrentV1(admitted: ShellDialogSessionV1, target: ShellDialogSessionV1, ownerCurrent: boolean): boolean {
  return ownerCurrent && shellDialogSessionIsCurrentV1(admitted, target);
}
//#endregion 🏁️OperationSettle
//#endregion FrameworkOsShell

export function operationSettleKeyV1(instanceId: number, operation: bigint): string { return `${instanceId}:${operation}`; }

/** 🏁️ Bounded completions and waiters retain the exact emitting plugin handle. */
export function createOperationSettleV1() {
  type Handle = import("../../🔌️PluginRuntime/🧷️handle-contract/🟦️.ts").PluginWasmHandle;
  type Completion = import("../../🔌️PluginRuntime/🧷️handle-contract/🟦️.ts").PluginOperationCompletion;
  type Waiter = { resolve: (value: Completion | null) => void };
  const handles = new WeakMap<Handle, number>();
  let nextHandle = 0;
  const handleId = (handle: Handle) => {
    let id = handles.get(handle);
    if (id === undefined) { id = ++nextHandle; handles.set(handle, id); }
    return id;
  };
  const keyOf = (handle: Handle, instanceId: number, operation: bigint) => `${handleId(handle)}:${operationSettleKeyV1(instanceId, operation)}`;
  const laneOf = (handle: Handle, instanceId: number) => `${handleId(handle)}:${instanceId}`;
  const waiters = new Map<string, Waiter>();
  const settled = new Map<string, Completion>();
  return {
    settle(handle: Handle, completion: Completion): void {
      const key = keyOf(handle, completion.instanceId, completion.operation);
      operationProgressedV1(laneOf(handle, completion.instanceId), completion.operation);
      const waiter = waiters.get(key);
      if (waiter) { waiter.resolve(completion); return; }
      if (completion.fault === undefined && settled.get(key)?.fault !== undefined) return;
      settled.delete(key);
      settled.set(key, completion);
      if (settled.size > OPERATION_SETTLE_RING_SLOTS) settled.delete(settled.keys().next().value!);
    },
    wait(handle: Handle, instanceId: number, operation: bigint | undefined, signal?: AbortSignal): Promise<Completion | null> {
      if (operation === undefined) return Promise.resolve(null);
      const key = keyOf(handle, instanceId, operation);
      const existing = settled.get(key);
      if (existing !== undefined) { settled.delete(key); return Promise.resolve(existing); }
      if (signal?.aborted || waiters.size >= OPERATION_SETTLE_WAITER_SLOTS || waiters.has(key)) return Promise.resolve(null);
      return new Promise(resolve => {
        const finish = (value: Completion | null) => { waiters.delete(key); stop(); signal?.removeEventListener("abort", abort); resolve(value); };
        const abort = () => finish(null);
        const stop = watchOperationStallV1(laneOf(handle, instanceId), operation, abort);
        waiters.set(key, { resolve: finish });
        signal?.addEventListener("abort", abort, { once: true });
      });
    },
  };
}

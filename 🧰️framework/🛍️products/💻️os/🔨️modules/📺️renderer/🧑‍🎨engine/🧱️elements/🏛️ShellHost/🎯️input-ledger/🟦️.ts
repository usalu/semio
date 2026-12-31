import type { ResolvedPluginViewState } from "@semio-tech/framework";
// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/ShellHost/input-ledger/component.ts
/** 🎯️ The Input Causality Ledger — every host input (a pointer gesture, a utility or tool toggle,
 * a ribbon action, a guest follow-up) is ONE ledger entry with provenance, and every entry reaches a
 * typed terminal outcome: `applied`, `superseded` or `refused(reason)`. No React, no shell imports, so
 * every law here runs over a fixture without the shell's element graph (the same separation
 * `🔀️surface-switch` keeps).
 *
 * The laws this module carries (ticket 26/09/16/INPUT-CAUSALITY-LEDGER, design §1):
 *   L1 admit or refuse, never drop — an input's outcome is always one of the three above, awaitable;
 *   L2 causal closure — a guest follow-up to input N sorts BEFORE any later input (`causalOrderKeyV1`);
 *   L3 versioned registers — host-owned interaction state is `{ value, generation }` written by CAS
 *      (`createVersionedRegisterV1`), never gated by a wall clock;
 *   L4 batched samples — a gesture's samples are appended to one owed batch, never dropped, with at most
 *      one send in flight (`createGestureSampleLaneV1`, the accumulating twin of
 *      `createContinuousGestureLane`).
 *
 * What this replaced: `ShellHost`'s `lastUtilityArmAtRef` 8 s "echo-off" window (commit 46c3cb9de0),
 * which swallowed a user's toggle-off click within 8 s of arming a utility, and the per-`pointermove`
 * guest round trip that made a one-second marquee drain for 1–3 s after mouseup. */
// #endregion 🧲️Header

import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";
import { backgroundWorkOvertakenV1 } from "../🏁️operation-settle/background-fault.ts";

//#region 🪪️Provenance
/** 🪪️ Who issued an input. `user` is a CONTROL press (a button, a menu row, a keybinding, a picker) — the
 * one origin whose refusals may become a notice; `gesture` is a pointer/camera stream a scene host
 * (canvas, world, map, board) derived from raw input — the surface is its own feedback, so a refused
 * gesture is logged, never toasted (a 60 Hz `setCamera` that the guest refuses would otherwise toast once
 * per throttle window for as long as the user orbits — measured on process3d); `guest` is a follow-up the
 * guest armed (`replayShellCommand`, `dispatchAction`, `setActiveUtility` effects); `tutorial` and
 * `replay` are the director/recorder lanes; `tick` is a self-gating background loop. */
/** 🎬️ Who caused this input. `agent` is an MCP client driving this shell over `/bridge`
 * (`📓️lb1-live-bridge-action-routing.md`): its edits go through the SAME funnel as a human's, so
 * they obey every gate and land in the same history — but they are attributable, and they raise no
 * transient notice (the human did not ask for one; the agent reads the typed outcome instead). */
export type InputOriginV1 = "user" | "gesture" | "guest" | "tutorial" | "replay" | "tick" | "agent";

export type InputProvenanceV1 = Readonly<{
  /** 🪟️ The window instance the input addresses, or `null` for a mode-level / windowless input. */
  windowId: string | null;
  /** 🔢️ Monotonic per ledger. */
  inputSeq: number;
  /** 🔗️ The `inputSeq` whose guest answer produced this entry, or `null` for a root input. */
  causedBy: number | null;
  origin: InputOriginV1;
}>;

/** 🎯️ The host-side action shape: the generated wire `ActionDescriptor` fields plus optional provenance.
 * Provenance never crosses to the guest — it is the host's bookkeeping, stamped by the ledger when absent. */
export type ShellInputActionV1 = Readonly<{
  controllerId: string;
  action: string;
  callerViewState?: ResolvedPluginViewState;
  commandAddress?: Readonly<{ owner: { plugin: { pluginId: string } } | { app: { pluginId: string; appId: string } } | { mode: { pluginId: string; appId: string; modeId: string } }; commandId: string }>;
  args?: unknown;
  /** 🎯️ The program a control was built for: the funnel addresses exactly it or refuses, whatever took focus meanwhile. */
  targetProgram?: Readonly<{ pluginId: string; appId: string; instanceId: number; spawnedId: string | null }>;
  /** 🪟️ The issuing shortcut’s window and mount, captured before deferred dispatch. */
  shortcutWindow?: Readonly<{ id: string | null; mount: symbol | null }>;
  /** 🎯️ The exact mounted row that issued a keyboard focus request. */
  shortcutRow?: HTMLElement;
  /** 🪪️ `inputSeq` is re-minted by `issue`, so a caller stamping a follow-up names only what it knows. */
  provenance?: Omit<InputProvenanceV1, "inputSeq"> & Partial<Pick<InputProvenanceV1, "inputSeq">>;
}>;

/** 🪟️ Binds a retained control to its owning window without changing domain arguments. */
export function inputActionWithWindowV1(action: ShellInputActionV1, windowId: string): ShellInputActionV1 {
  return { ...action, provenance: { ...action.provenance, windowId, origin: action.provenance?.origin ?? "user", causedBy: action.provenance?.causedBy ?? null } };
}

/** 🔏️ The one dispatcher every control inside a window's body or chrome (rail, utility bar, engagement, measures, media transport) emits through: each input is stamped with that window's own id, so the focused window never claims it. Window-less global commands keep the bare dispatcher. */
export function windowOwnedDispatchV1<Rest extends readonly unknown[], Out>(dispatch: (action: ShellInputActionV1, ...rest: Rest) => Out, windowId: string): (action: ShellInputActionV1, ...rest: Rest) => Out {
  return (action, ...rest) => dispatch(inputActionWithWindowV1(action, windowId), ...rest);
}

/** 🧭️ Control ownership precedes explicit chrome targets and the currently focused window. */
export function inputActionWindowV1(action: ShellInputActionV1, focusedWindowId: string | null): string | null {
  if (action.shortcutWindow) return action.shortcutWindow.id;
  const args = action.args as { windowId?: unknown } | null | undefined;
  return action.provenance?.windowId ?? (typeof args?.windowId === "string" ? args.windowId : focusedWindowId);
}

/** ⌨️ Captures a shortcut’s program and window mounts before a gesture barrier can delay its dispatch. */
export function captureShortcutDispatchV1<Out>(dispatch: (action: ShellInputActionV1) => Out, program: NonNullable<ShellInputActionV1["targetProgram"]>, focusedWindowId: string | null, mounts: ReadonlyMap<string, symbol>): (action: ShellInputActionV1) => Out {
  const owner = { ...program }, capturedMounts = new Map(mounts);
  return (action) => {
    const id = inputActionWindowV1(action, focusedWindowId);
    return dispatch({ ...action, targetProgram: owner, shortcutWindow: { id, mount: id === null ? null : capturedMounts.get(id) ?? null } });
  };
}

/** 🔗️ The sort key L2 dequeues by: a follow-up inherits its cause's position, a root input its own. */
export function causalOrderKeyV1(provenance: Pick<InputProvenanceV1, "inputSeq" | "causedBy">): number {
  return provenance.causedBy ?? provenance.inputSeq;
}

/** 🔗️ Total order over entries: causal key first, then issue order — a stable sort key for any queue. */
export function compareCausalV1(a: Pick<InputProvenanceV1, "inputSeq" | "causedBy">, b: Pick<InputProvenanceV1, "inputSeq" | "causedBy">): number {
  const key = causalOrderKeyV1(a) - causalOrderKeyV1(b);
  return key !== 0 ? key : a.inputSeq - b.inputSeq;
}
//#endregion 🪪️Provenance

//#region 🚦️Outcome
/** 🚦️ Why an input was refused. Every reason maps to exactly one former silent `return` in `onAction` or one
 * transport rejection, so a refusal always names its gate. */
export type InputRefusalReasonV1 =
  | "no-session"
  | "stale-generation"
  | "instance-sealed"
  | "instance-retired"
  | "queue-full"
  | "undeclared-action"
  | "viewer-read-only"
  | "owner-mismatch"
  | "view-state-unresolved"
  | "mutation-rejected"
  | "dispatch-failed"
  | "not-applied"
  | "completion-unconfirmed"
  | "catching-up"
  | "document-switching";

/** 🧾️ Exact native terminal identity for one committed document mutation. Decimal strings preserve
 * both u64 lanes across JSON, logs and renderer state without JavaScript number narrowing. */
export type InputCommitReceiptV1 = Readonly<{ operation: string; revision: string }>;

/** 🩺️ Structured native refusal detail retained for the issuing control. Presentation maps the stable code through
 * localized labels; message is diagnostic evidence and is never parsed for semantics. */
export type InputDiagnosticV1 = Readonly<{
  code: string;
  message: string;
  span?: Readonly<{ line: number; column: number; length: number }>;
  params?: Readonly<Record<string, string>>;
}>;

/** 🧽️ Terminal refusal recovery: discard only the submitted draft, or retain it for correction. */
export type InputDraftDispositionV1 = "discard" | "retain";

export type InputOutcomeV1 =
  | Readonly<{ kind: "applied"; inputSeq: number; commit?: InputCommitReceiptV1; output?: unknown }>
  | Readonly<{ kind: "superseded"; inputSeq: number; by: number }>
  | Readonly<{ kind: "refused"; inputSeq: number; reason: InputRefusalReasonV1; retryable: boolean; detail?: string; diagnostic?: InputDiagnosticV1; draftDisposition?: InputDraftDispositionV1 }>;

/** 🔁️ Whether a refusal is worth retrying unchanged: a full queue or a stale owner drains; a sealed instance,
 * an undeclared action or a read-only viewer never becomes admissible by waiting. */
export const INPUT_REFUSAL_RETRYABLE_V1: Readonly<Record<InputRefusalReasonV1, boolean>> = {
  "no-session": false,
  "stale-generation": false,
  "instance-sealed": false,
  "instance-retired": false,
  "queue-full": true,
  "undeclared-action": false,
  "viewer-read-only": false,
  "owner-mismatch": true,
  "view-state-unresolved": false,
  "mutation-rejected": false,
  "dispatch-failed": true,
  "not-applied": true,
  "completion-unconfirmed": false,
  "catching-up": true,
  "document-switching": true,
};

/** 🔇️ Reasons a USER-origin refusal is shown as a shell notice. A guest echo that lost a CAS race is logged,
 * never toasted — it is not the user's mistake. Sealed/retired instances already print one typed line each. */
export const INPUT_REFUSAL_NOTIFIED_V1: Readonly<Record<InputRefusalReasonV1, boolean>> = {
  "no-session": false,
  "stale-generation": true,
  "instance-sealed": false,
  "instance-retired": false,
  "queue-full": true,
  "undeclared-action": true,
  "viewer-read-only": true,
  "owner-mismatch": true,
  "view-state-unresolved": true,
  "mutation-rejected": true,
  "dispatch-failed": true,
  "not-applied": true,
  "completion-unconfirmed": true,
  "catching-up": true,
  "document-switching": true,
};

export function inputCommitReceiptV1(operation: bigint, revision: bigint): InputCommitReceiptV1 {
  if (operation < 0n || operation > 0xffff_ffff_ffff_ffffn || revision < 0n || revision > 0xffff_ffff_ffff_ffffn) throw new RangeError("input commit receipt lanes must fit u64");
  return { operation: operation.toString(10), revision: revision.toString(10) };
}

/** 🔗️ Whether one retained input publication is the exact native commit acknowledged by an applied
 * outcome. Value equality and binding guards deliberately do not participate in this proof. */
export function inputCommitReceiptMatchesPublicationV1(outcome: InputOutcomeV1, publicationRevision: string | null | undefined): boolean {
  return outcome.kind === "applied" && outcome.commit !== undefined && publicationRevision !== null && publicationRevision !== undefined && /^(0|[1-9][0-9]*)$/u.test(publicationRevision) && outcome.commit.revision === publicationRevision;
}

export function inputAppliedV1(inputSeq: number, commit?: InputCommitReceiptV1): InputOutcomeV1 {
  return commit === undefined ? { kind: "applied", inputSeq } : { kind: "applied", inputSeq, commit };
}

export function inputSupersededV1(inputSeq: number, by: number): InputOutcomeV1 {
  return { kind: "superseded", inputSeq, by };
}

/** 🧬️ Narrows a decoded native Fault into the bounded refusal detail controls consume. */
export function inputDiagnosticV1(value: unknown): InputDiagnosticV1 | undefined {
  if (typeof value !== "object" || value === null) return undefined;
  const source = value as { readonly code?: unknown; readonly message?: unknown; readonly span?: unknown; readonly params?: unknown };
  if (typeof source.code !== "string" || source.code.length === 0 || typeof source.message !== "string") return undefined;
  const diagnostic: { code: string; message: string; span?: { line: number; column: number; length: number }; params?: Record<string, string> } = { code: source.code, message: source.message };
  if (typeof source.span === "object" && source.span !== null) {
    const span = source.span as { readonly line?: unknown; readonly column?: unknown; readonly length?: unknown };
    if ([span.line, span.column, span.length].every((lane) => typeof lane === "number" && Number.isInteger(lane) && lane >= 0 && lane <= 0xffff_ffff)) diagnostic.span = { line: span.line as number, column: span.column as number, length: span.length as number };
  }
  if (typeof source.params === "object" && source.params !== null && !Array.isArray(source.params)) {
    const params = Object.fromEntries(Object.entries(source.params).filter((entry): entry is [string, string] => typeof entry[1] === "string"));
    if (Object.keys(params).length > 0) diagnostic.params = params;
  }
  return diagnostic;
}

export function inputRefusedV1(inputSeq: number, reason: InputRefusalReasonV1, detail?: string, diagnostic?: InputDiagnosticV1, draftDisposition?: InputDraftDispositionV1): InputOutcomeV1 {
  return {
    kind: "refused",
    inputSeq,
    reason,
    retryable: INPUT_REFUSAL_RETRYABLE_V1[reason],
    ...(detail === undefined ? {} : { detail }),
    ...(diagnostic === undefined ? {} : { diagnostic }),
    ...(draftDisposition === undefined ? {} : { draftDisposition }),
  };
}

/** 🧾️ A refusal detail that keeps the fault's own message next to its code, so a ledger line says what the operation waited on instead of only the code. */
export function faultRefusalDetailV1(code: string, message: string | undefined): string {
  return message === undefined || message.length === 0 || message === code ? code : `${code}: ${message}`;
}

/** 🗣️ One plain console line per refusal — never `[TRACE]`-gated, so a swallowed click is greppable. */
export function inputRefusalTextV1(action: string, outcome: Extract<InputOutcomeV1, { kind: "refused" }>, provenance: InputProvenanceV1): string {
  const where = provenance.windowId === null ? "" : ` window=${provenance.windowId}`;
  const cause = provenance.causedBy === null ? "" : ` causedBy=#${provenance.causedBy}`;
  const detail = outcome.detail === undefined ? "" : ` — ${faultRefusalDetailV1(outcome.detail, outcome.diagnostic?.code === outcome.detail ? outcome.diagnostic.message : undefined)}`;
  return `input #${outcome.inputSeq} ${action} refused: ${outcome.reason} (${provenance.origin}${where}${cause})${detail}`;
}

/** 🔔️ Should a user-facing notice fire for this refusal? Only a CONTROL-originated input (`user`, or the
 * tutorial/replay lanes replaying one) may toast, and only for the reasons the table admits; `gesture`,
 * `guest` and `tick` origins are logged only unless the action commits a gesture. */
/** 🔔️ Whether an input origin represents a control whose refusal can notify the person. */
export function inputOriginNotifiesV1(origin: InputOriginV1): boolean {
  return origin === "user" || origin === "tutorial" || origin === "replay";
}

export function inputActionNotifiesV1(origin: InputOriginV1, action: string): boolean {
  return inputOriginNotifiesV1(origin) || COMMITTING_GESTURES_V1.has(action);
}

export function inputRefusalNotifiesV1(outcome: Extract<InputOutcomeV1, { kind: "refused" }>, provenance: InputProvenanceV1, action = ""): boolean {
  return inputActionNotifiesV1(provenance.origin, action) && INPUT_REFUSAL_NOTIFIED_V1[outcome.reason];
}

/** ✍️ Gestures whose release commits: a refused one is a lost edit, so it is shown like a refused command. */
const COMMITTING_GESTURES_V1: ReadonlySet<string> = new Set(["worldPointerDown", "worldPointerUp", "engagementSubmit", "previewResult"]);

/** 🔔️ A shell fault subscriber owns router fan-out; other completions retain their notice. */
export function completionFaultNotifiesV1(quiet: boolean, settling: boolean, shellSubscriber: boolean): boolean { return !quiet && !(settling && shellSubscriber); }

/** 🧯️ What a person is told when an operation ends in a fault; `null` when notice is quiet, for one that did not, and for an overtaken attempt, which its dispatch gives again and refuses by itself when every attempt was overtaken. */
export function refusedCompletionNoticeV1(completion: { readonly fault?: { readonly fault: { readonly code: string } } } | null, locale: string, quiet = false): string | null {
  const code = completion?.fault?.fault.code;
  if (quiet || code === undefined || backgroundWorkOvertakenV1(code)) return null;
  return localizedLabelTextV1({ en: `The last change was not made (${code}).`, de: `Die letzte Änderung wurde nicht durchgeführt (${code}).` }, locale);
}
//#endregion 🚦️Outcome

//#region 📒️Ledger
export type InputLedgerEntryV1 = Readonly<{ provenance: InputProvenanceV1; controllerId: string; action: string }>;

export type InputLedgerCensusV1 = Readonly<{
  issued: number;
  applied: number;
  superseded: number;
  refused: Readonly<Record<InputRefusalReasonV1, number>>;
  pending: number;
}>;

/** 🎬️ One remembered dispatch, newest last — the DOM renderer's twin of the wgpu target's own chrome
 * ledger (`🗣️Interpreter/🎯️targets/🧊️wgpu/🦀️.rs`, region `🎯️ChromeLedger`), so a behavioural-parity probe
 * reads ONE shape from both renderers instead of counting console lines on one side and actions on the
 * other (ticket 26/09/17/WGPU-RENDERER-REACT-PARITY, packet W5b). Bounded by `historySlots`. */
export type InputLedgerRecordV1 = Readonly<{ inputSeq: number; controllerId: string; action: string; origin: InputOriginV1; windowId: string | null; causedBy: number | null; outcome: InputOutcomeV1 | null }>;

export type InputLedgerV1 = {
  /** 📥️ Mints the next entry. A descriptor that already carries provenance (a re-issued or guest-caused
   * action) keeps its `causedBy`/`origin`/`windowId` and receives a fresh `inputSeq`. */
  readonly issue: (action: ShellInputActionV1, defaults?: Partial<Pick<InputProvenanceV1, "windowId" | "origin" | "causedBy">>) => InputLedgerEntryV1;
  /** 🏁️ Records the terminal outcome of `inputSeq` exactly once; a second settle of the same entry is
   * ignored (the first outcome wins), so a watchdog and a late completion cannot disagree. */
  readonly settle: (outcome: InputOutcomeV1) => boolean;
  /** 🏁️ Resolves with the outcome — immediately when already settled, otherwise when `settle` lands. Past
   * `waiterSlots` concurrent waiters the promise resolves with the entry's current state
   * (`{ kind: "applied" }` is NOT assumed: an unknown entry resolves to a `dispatch-failed` refusal). */
  readonly settled: (inputSeq: number) => Promise<InputOutcomeV1>;
  readonly outcome: (inputSeq: number) => InputOutcomeV1 | null;
  readonly entry: (inputSeq: number) => InputLedgerEntryV1 | null;
  readonly census: () => InputLedgerCensusV1;
  /** 🎬️ The last `limit` entries in issue order, settled and open alike — an open entry answers a `null`
   * outcome rather than being hidden, so an input that never terminated is visible as itself. */
  readonly recent: (limit?: number) => readonly InputLedgerRecordV1[];
  readonly pending: () => number;
};

/** 📏️ Concurrent `settled` waiters (mirrors `OPERATION_SETTLE_WAITER_SLOTS`) and how many settled entries are
 * remembered for a late `outcome()` read before the oldest falls off. */
export const INPUT_LEDGER_WAITER_SLOTS_V1 = 64;
export const INPUT_LEDGER_HISTORY_SLOTS_V1 = 256;

function freshRefusalCounts(): Record<InputRefusalReasonV1, number> {
  return {
    "no-session": 0,
    "stale-generation": 0,
    "instance-sealed": 0,
    "instance-retired": 0,
    "queue-full": 0,
    "undeclared-action": 0,
    "viewer-read-only": 0,
    "owner-mismatch": 0,
    "view-state-unresolved": 0,
    "mutation-rejected": 0,
    "dispatch-failed": 0,
    "not-applied": 0,
    "completion-unconfirmed": 0,
    "catching-up": 0,
    "document-switching": 0,
  };
}

export function createInputLedgerV1(options?: { readonly waiterSlots?: number; readonly historySlots?: number; readonly seqBase?: number }): InputLedgerV1 {
  const waiterSlots = options?.waiterSlots ?? INPUT_LEDGER_WAITER_SLOTS_V1;
  const historySlots = options?.historySlots ?? INPUT_LEDGER_HISTORY_SLOTS_V1;
  let nextSeq = options?.seqBase ?? 0;
  const open = new Map<number, InputLedgerEntryV1>();
  const closed = new Map<number, { readonly entry: InputLedgerEntryV1; readonly outcome: InputOutcomeV1 }>();
  const waiters = new Map<number, ((outcome: InputOutcomeV1) => void)[]>();
  let waiterCount = 0;
  const counts = { issued: 0, applied: 0, superseded: 0, refused: freshRefusalCounts() };

  const record = (entry: InputLedgerEntryV1, outcome: InputOutcomeV1 | null): InputLedgerRecordV1 => ({ inputSeq: entry.provenance.inputSeq, controllerId: entry.controllerId, action: entry.action, origin: entry.provenance.origin, windowId: entry.provenance.windowId, causedBy: entry.provenance.causedBy, outcome });

  const forget = (): void => {
    while (closed.size > historySlots) {
      const oldest = closed.keys().next().value;
      if (oldest === undefined) break;
      closed.delete(oldest);
    }
  };

  return {
    issue(action, defaults) {
      nextSeq += 1;
      const given = action.provenance;
      const provenance: InputProvenanceV1 = {
        windowId: given?.windowId ?? defaults?.windowId ?? null,
        inputSeq: nextSeq,
        causedBy: given?.causedBy ?? defaults?.causedBy ?? null,
        origin: given?.origin ?? defaults?.origin ?? "user",
      };
      const entry: InputLedgerEntryV1 = { provenance, controllerId: action.controllerId, action: action.action };
      open.set(nextSeq, entry);
      counts.issued += 1;
      return entry;
    },
    settle(outcome) {
      const entry = open.get(outcome.inputSeq);
      if (entry === undefined) return false;
      open.delete(outcome.inputSeq);
      closed.set(outcome.inputSeq, { entry, outcome });
      forget();
      if (outcome.kind === "applied") counts.applied += 1;
      else if (outcome.kind === "superseded") counts.superseded += 1;
      else counts.refused[outcome.reason] += 1;
      const pending = waiters.get(outcome.inputSeq);
      if (pending !== undefined) {
        waiters.delete(outcome.inputSeq);
        waiterCount -= pending.length;
        for (const resolve of pending) resolve(outcome);
      }
      return true;
    },
    settled(inputSeq) {
      const done = closed.get(inputSeq);
      if (done !== undefined) return Promise.resolve(done.outcome);
      if (!open.has(inputSeq)) return Promise.resolve(inputRefusedV1(inputSeq, "dispatch-failed", "unknown input"));
      if (waiterCount >= waiterSlots) return Promise.resolve(inputRefusedV1(inputSeq, "dispatch-failed", "waiter slots exhausted"));
      return new Promise<InputOutcomeV1>((resolve) => {
        const list = waiters.get(inputSeq) ?? [];
        list.push(resolve);
        waiters.set(inputSeq, list);
        waiterCount += 1;
      });
    },
    recent(limit) {
      const rows = [...[...closed.values()].map((done) => record(done.entry, done.outcome)), ...[...open.values()].map((entry) => record(entry, null))].sort((a, b) => a.inputSeq - b.inputSeq);
      return rows.slice(Math.max(0, rows.length - (limit ?? historySlots)));
    },
    outcome: (inputSeq) => closed.get(inputSeq)?.outcome ?? null,
    entry: (inputSeq) => open.get(inputSeq) ?? closed.get(inputSeq)?.entry ?? null,
    census: () => ({ issued: counts.issued, applied: counts.applied, superseded: counts.superseded, refused: { ...counts.refused }, pending: open.size }),
    pending: () => open.size,
  };
}
//#endregion 📒️Ledger

//#region 🔢️VersionedRegister
/** 🔢️ A host-owned interaction register (active utility per window, active tool, …): the value plus the
 * generation that produced it. A widget renders BOTH and stamps the generation it rendered onto the input it
 * emits, so a write that observed a stale generation is refused instead of racing. */
export type VersionedRegisterV1<T> = Readonly<{ value: T; generation: number }>;

export type VersionedWriteV1<T> =
  | Readonly<{ kind: "applied"; register: VersionedRegisterV1<T>; changed: boolean }>
  | Readonly<{ kind: "refused"; reason: "stale-generation"; register: VersionedRegisterV1<T>; expected: number }>;

export type VersionedRegisterCellV1<T> = {
  readonly read: () => VersionedRegisterV1<T>;
  readonly retire: (value: T) => void;
  readonly subscribe: (notify: () => void) => () => void;
  /** ✍️ Compare-and-set. `expectedGeneration === null` is the UNCONDITIONAL write reserved for the shell's own
   * authoritative paths (a session switch, a tool activation clearing every window's utility); every
   * widget- or guest-originated write passes the generation it observed. */
  readonly write: (next: T, expectedGeneration: number | null) => VersionedWriteV1<T>;
};

export function createVersionedRegisterV1<T>(initial: T, equals: (a: T, b: T) => boolean = Object.is): VersionedRegisterCellV1<T> {
  const listeners = new Set<() => void>();
  let register: VersionedRegisterV1<T> = { value: initial, generation: 0 };
  return {
    read: () => register,
    retire(value) {
      register = { value, generation: register.generation + 1 };
      for (const notify of listeners) notify();
    },
    subscribe(notify) {
      listeners.add(notify);
      return () => { listeners.delete(notify); };
    },
    write(next, expectedGeneration) {
      if (expectedGeneration !== null && expectedGeneration !== register.generation) {
        return { kind: "refused", reason: "stale-generation", register, expected: expectedGeneration };
      }
      const changed = !equals(register.value, next);
      if (changed) {
        register = { value: next, generation: register.generation + 1 };
        for (const notify of listeners) notify();
      }
      return { kind: "applied", register, changed };
    },
  };
}

/** 🧰️ Invalidates retired window utilities and their previously observed generations. */
export function retireWindowUtilityRegistersV1(cells: ReadonlyMap<string, VersionedRegisterCellV1<string | null>>, retired: (windowId: string) => boolean): void {
  for (const [windowId, cell] of cells) if (retired(windowId)) cell.retire(null);
}

/** 🧭️ Holds each live application instance's active tool and its generation. */
export function createToolRegistersV1() {
  const cells = new Map<string, VersionedRegisterCellV1<string | null>>();
  const listeners = new Set<(app: string) => void>();
  return {
    read: (app: string) => cells.get(app)?.read().value ?? null,
    subscribe(listener: (app: string) => void) {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
    forApp(app: string): VersionedRegisterCellV1<string | null> {
      const current = cells.get(app);
      if (current) return current;
      const register = createVersionedRegisterV1<string | null>(null);
      const cell: VersionedRegisterCellV1<string | null> = {
        read: register.read,
        subscribe: register.subscribe,
        retire(value) {
          register.retire(value);
          if (cells.get(app) === cell) for (const listener of listeners) listener(app);
        },
        write(value, expected) {
          const result = register.write(value, expected);
          if (result.kind === "applied" && result.changed && cells.get(app) === cell) {
            for (const listener of listeners) listener(app);
          }
          return result;
        },
      };
      cells.set(app, cell);
      return cell;
    },
    retain(live: ReadonlySet<string>): void {
      for (const app of cells.keys()) if (!live.has(app)) cells.delete(app);
    },
  };
}

/** 🧰️ Pure P5 activation decision, unchanged from `ShellHelpers.resolveUtilityActivation`: an empty request or
 * re-requesting the active utility deactivates; otherwise the requested one becomes active. */
export function resolveUtilityActivationV1(current: string | null | undefined, requested: string, select = false): string | null {
  return requested === "" ? null : select || (current ?? null) !== requested ? requested : null;
}

/** 🔢️ The `expectedGeneration` an input carries, read off its args: a finite non-negative integer, or `null`
 * when the emitter did not observe a register (an unconditional shell-authoritative write, or a legacy caller). */
export function expectedGenerationFromArgsV1(args: unknown): number | null {
  if (typeof args !== "object" || args === null) return null;
  const raw = (args as { readonly expectedGeneration?: unknown }).expectedGeneration;
  return typeof raw === "number" && Number.isSafeInteger(raw) && raw >= 0 ? raw : null;
}
//#endregion 🔢️VersionedRegister

//#region 🔔️RefusalNotice
/** 🗣️ Notice text per reason, authored in the unit that decides the refusal (the `🔀️surface-switch` rule):
 * no shell i18n import, `locale` picks, an unknown locale renders every language joined by ` | `. */
export type InputRefusalLabelV1 = { readonly en: string; readonly de: string };
export const INPUT_REFUSAL_LABELS_V1: Readonly<Record<InputRefusalReasonV1, InputRefusalLabelV1>> = {
  "no-session": { en: "No app session is open.", de: "Keine App-Sitzung geöffnet." },
  "stale-generation": { en: "That control changed under you — try again.", de: "Das Bedienelement hat sich geändert — bitte erneut versuchen." },
  "instance-sealed": { en: "That app instance was switched away.", de: "Diese App-Instanz wurde gewechselt." },
  "instance-retired": { en: "That app instance was restarted.", de: "Diese App-Instanz wurde neu gestartet." },
  "queue-full": { en: "Too many inputs are still being processed — wait a moment.", de: "Zu viele Eingaben in Bearbeitung — bitte kurz warten." },
  "undeclared-action": { en: "This app does not declare that action.", de: "Diese App kennt diese Aktion nicht." },
  "viewer-read-only": { en: "The viewer is read-only.", de: "Der Betrachter ist schreibgeschützt." },
  "owner-mismatch": { en: "The document owner changed — try again.", de: "Der Dokumentbesitzer hat gewechselt — bitte erneut versuchen." },
  "view-state-unresolved": { en: "That window is no longer open.", de: "Dieses Fenster ist nicht mehr geöffnet." },
  "mutation-rejected": { en: "The change was rejected.", de: "Die Änderung wurde abgelehnt." },
  "dispatch-failed": { en: "The input could not be delivered.", de: "Die Eingabe konnte nicht zugestellt werden." },
  "completion-unconfirmed": { en: "The app has not confirmed completion. Check the result before trying again.", de: "Die App hat den Abschluss noch nicht bestätigt. Bitte prüfe das Ergebnis vor einem erneuten Versuch." },
  "not-applied": { en: "Not applied — the document is reopening. Try again.", de: "Nicht angewendet — das Dokument wird neu geöffnet. Bitte erneut versuchen." },
  "catching-up": { en: "Not applied — the document is still catching up with the hub. Try again in a moment.", de: "Nicht angewendet — das Dokument gleicht sich noch mit dem Hub ab. Bitte gleich erneut versuchen." },
  "document-switching": { en: "Not applied — another document was being opened. Try again once it is shown.", de: "Nicht angewendet — ein anderes Dokument wurde gerade geöffnet. Bitte erneut versuchen, sobald es angezeigt wird." },
};
export function inputRefusalNoticeTextV1(reason: InputRefusalReasonV1, locale: string): string {
  return localizedLabelTextV1(INPUT_REFUSAL_LABELS_V1[reason], locale);
}

export type RefusalNoticeThrottleV1 = {
  /** 🔔️ `true` at most once per `windowMs` per reason — a burst of identical refusals is one toast. */
  readonly admit: (reason: InputRefusalReasonV1, nowMs: number) => boolean;
};

export const INPUT_REFUSAL_NOTICE_WINDOW_MS_V1 = 2_000;

export function createRefusalNoticeThrottleV1(windowMs: number = INPUT_REFUSAL_NOTICE_WINDOW_MS_V1): RefusalNoticeThrottleV1 {
  const lastAt = new Map<InputRefusalReasonV1, number>();
  return {
    admit(reason, nowMs) {
      const previous = lastAt.get(reason);
      if (previous !== undefined && nowMs - previous < windowMs) return false;
      lastAt.set(reason, nowMs);
      return true;
    },
  };
}
//#endregion 🔔️RefusalNotice

//#region 🖱️GestureSampleLane
/** 🖱️ One phase of a pointer gesture as the lane sends it. `begin` and `end`/`cancel` are discrete (never
 * merged); consecutive `live` samples merge into ONE batch, oldest first. */
export type GesturePhaseV1 = "begin" | "live" | "end" | "cancel";

export type GestureSendV1<Sample, Extra> =
  | Readonly<{ phase: "begin"; gestureId: number; sample: Sample; extra: Extra }>
  | Readonly<{ phase: "live"; gestureId: number | null; samples: readonly Sample[] }>
  | Readonly<{ phase: "end"; gestureId: number; sample: Sample; extra: Extra }>
  | Readonly<{ phase: "cancel"; gestureId: number; sample: Sample | null }>;

export type GestureSampleLanePortsV1<Sample, Extra> = Readonly<{
  /** 📤️ One send; its promise settles when the receiver has finished with it (the `onAction` promise). */
  readonly send: (item: GestureSendV1<Sample, Extra>) => void | Promise<unknown>;
  readonly onFault?: (error: unknown) => void;
  /** 📏️ Samples one live batch may carry before the lane starts a new batch item behind it (bounds one
   * command's wire size; a long stall still loses nothing, it costs one more send). */
  readonly maxBatch?: number;
  /** 🌊️ What a full live batch does with the next sample: `split` (default) starts one more batch behind it and loses nothing; `newest` keeps the batch at `maxBatch` by dropping its oldest sample, so a stalled receiver sees where the pointer is, not where it was. */
  readonly overflow?: () => "split" | "newest";
}>;

/** 🚧️ A viewport queue whose outstanding input must settle before a key command can run. */
export type GestureBarrierLaneV1 = Readonly<{
  pending(): boolean;
  after(run: () => void | Promise<unknown>): void;
  /** ✋️ Settles when the press now held is released; `null` without one. */
  held?(): Promise<void> | null;
}>;

export type GestureSampleLaneV1<Sample, Extra> = GestureBarrierLaneV1 & {
  /** 🖱️ pointerdown: opens gesture `gestureId` (the ledger `inputSeq` of the press). */
  readonly begin: (gestureId: number, sample: Sample, extra: Extra) => void;
  /** 🖱️ pointermove: appended to the owed live batch (inside or outside a gesture — hover moves batch too). */
  readonly offer: (sample: Sample) => void;
  /** 🧺️ Appends one ordered delivery before the first sample can start a send. */
  readonly offerBatch: (samples: readonly Sample[]) => void;
  /** 🖱️ pointerup: discrete, always sent, always after every owed sample. */
  readonly end: (sample: Sample, extra: Extra) => void;
  /** 🖱️ pointerleave / capture loss: a cancel, never a forged release. No-op outside a gesture. */
  readonly cancel: (sample: Sample | null) => void;
  /** 🤫️ pointerup the utility declared pointless (its press already did the work and nothing moved): closes the active gesture with NO wire item. No-op outside a gesture. */
  readonly drop: () => void;
  readonly inFlight: () => boolean;
  readonly owed: () => number;
  readonly sent: () => number;
  readonly activeGesture: () => number | null;
};

export const GESTURE_LANE_MAX_BATCH_V1 = 256;

/** 🖱️ The accumulating twin of `createContinuousGestureLane`: at most ONE send in flight, and everything
 * offered while it is out is OWED — live samples merge into one ordered batch, `begin`/`end`/`cancel` stay
 * discrete items behind it in issue order. Properties, stated so they can fail:
 *   1. N moves during one round trip cost ONE send carrying all N samples in order (up to `maxBatch`);
 *   2. `begin` never overtakes a previous gesture's `end`, and `end` never overtakes owed samples;
 *   3. a refused/rejected send frees the lane and the owed items are still sent;
 *   4. full batches retain every sample in split mode and retain the latest samples in newest mode. */
export function createGestureSampleLaneV1<Sample, Extra>(ports: GestureSampleLanePortsV1<Sample, Extra>): GestureSampleLaneV1<Sample, Extra> {
  const maxBatch = Math.max(1, ports.maxBatch ?? GESTURE_LANE_MAX_BATCH_V1);
  type Owed = { phase: "task"; run: () => void | Promise<unknown> } | { phase: "begin"; gestureId: number; sample: Sample; extra: Extra } | { phase: "live"; gestureId: number | null; samples: Sample[] } | { phase: "end"; gestureId: number; sample: Sample; extra: Extra } | { phase: "cancel"; gestureId: number; sample: Sample | null };
  const owed: Owed[] = [];
  let head = 0;
  let inFlight = false;
  let sent = 0;
  let active: number | null = null;
  let press: PromiseWithResolvers<void> | null = null;
  const released = (): void => {
    press?.resolve();
    press = null;
  };

  const pump = (): void => {
    if (inFlight) return;
    const next = owed[head];
    if (next === undefined) return;
    head += 1;
    if (head === owed.length) { owed.length = 0; head = 0; }
    else if (head >= 64 && head * 2 >= owed.length) { owed.splice(0, head); head = 0; }
    inFlight = true;
    sent += 1;
    let settled: void | Promise<unknown>;
    try {
      settled = next.phase === "task" ? next.run() : ports.send(next.phase === "live" ? { phase: "live", gestureId: next.gestureId, samples: next.samples.slice() } : next);
    } catch (error) {
      inFlight = false;
      ports.onFault?.(error);
      pump();
      return;
    }
    if (settled === undefined || typeof (settled as Promise<unknown>).then !== "function") {
      inFlight = false;
      pump();
      return;
    }
    void (settled as Promise<unknown>)
      .catch((error: unknown) => ports.onFault?.(error))
      .finally(() => {
        inFlight = false;
        pump();
      });
  };

  const append = (sample: Sample): void => {
    const tail = owed[owed.length - 1];
    if (tail !== undefined && tail.phase === "live" && tail.gestureId === active && (tail.samples.length < maxBatch || ports.overflow?.() === "newest")) {
      if (tail.samples.length >= maxBatch) tail.samples.shift();
      tail.samples.push(sample);
    }
    else owed.push({ phase: "live", gestureId: active, samples: [sample] });
  };

  return {
    begin(gestureId, sample, extra) {
      active = gestureId;
      press ??= Promise.withResolvers<void>();
      owed.push({ phase: "begin", gestureId, sample, extra });
      pump();
    },
    offer(sample) {
      append(sample);
      pump();
    },
    offerBatch(samples) {
      for (const sample of samples) append(sample);
      pump();
    },
    end(sample, extra) {
      const gestureId = active;
      if (gestureId === null) return;
      active = null;
      owed.push({ phase: "end", gestureId, sample, extra });
      released();
      pump();
    },
    cancel(sample) {
      const gestureId = active;
      if (gestureId === null) return;
      active = null;
      owed.push({ phase: "cancel", gestureId, sample });
      released();
      pump();
    },
    drop() {
      active = null;
      released();
    },
    after(run) {
      owed.push({ phase: "task", run });
      pump();
    },
    pending: () => inFlight || head < owed.length,
    held: () => press?.promise ?? null,
    inFlight: () => inFlight,
    owed: () => owed.slice(head).reduce((count, item) => count + (item.phase === "live" ? item.samples.length : 1), 0),
    sent: () => sent,
    activeGesture: () => active,
  };
}
/** 🧭️ The canvas gesture lanes of this renderer realm, held weakly. Key-initiated commands that act on gesture state (Enter commits a draft, Escape cancels it, Delete deletes what a drag selected) must run in input order with the presses and releases the lane still owes, so they register a barrier here instead of racing the lane. */
const gestureLanesV1 = new WeakMap<object, Set<WeakRef<GestureBarrierLaneV1>>>();
const turnsRunningV1 = new WeakMap<object, number>();
const heldReleaseSourcesV1 = new WeakMap<object, Set<() => Promise<void> | null>>();

/** ✋️ Registers a held input source under its owning shell until the returned cleanup runs. */
export function registerHeldReleaseSourceV1(root: object, source: () => Promise<void> | null): () => void {
  const sources = heldReleaseSourcesV1.get(root) ?? new Set<() => Promise<void> | null>();
  const registered = () => source();
  heldReleaseSourcesV1.set(root, sources.add(registered));
  return () => { sources.delete(registered); if (sources.size === 0 && heldReleaseSourcesV1.get(root) === sources) heldReleaseSourcesV1.delete(root); };
}

/** 🔂️ Whether a turn behind the gesture lanes of `root` is running: what it asks for is already in that order. */
export const gestureTurnRunningV1 = (root: object): boolean => (turnsRunningV1.get(root) ?? 0) > 0;

/** 🖇️ Registers a canvas gesture lane under the shell that owns its canvas; the answer takes it out again. */
export function registerGestureLaneV1(root: object, lane: GestureBarrierLaneV1): () => void {
  const lanes = gestureLanesV1.get(root) ?? new Set<WeakRef<GestureBarrierLaneV1>>();
  for (const reference of lanes) if (reference.deref() === undefined) lanes.delete(reference);
  const reference = new WeakRef(lane);
  gestureLanesV1.set(root, lanes.add(reference));
  return () => void lanes.delete(reference);
}

/** 🚧️ Runs `run` after every press, move and release a lane has already been given (the lane owes them or has one in flight), and returns its promise; with no busy lane it runs at once. Each lane waits for `run` before sending what comes after the barrier, so the guest sees the key between the presses that preceded it and the ones that follow. With `holdIdle` the idle lanes wait too: a press made after a tool key is sent only once that tool is taken up, so it is drawn with it. */
export function runAfterGestureLanesV1<T>(root: object, run: () => Promise<T>, holdIdle = false): Promise<T> {
  const busy = [...(gestureLanesV1.get(root) ?? [])].map((reference) => reference.deref()).filter((lane): lane is GestureBarrierLaneV1 => lane !== undefined && (holdIdle || lane.pending()));
  if (busy.length === 0) return run();
  const unblock = Promise.withResolvers<void>();
  return new Promise<T>((resolve, reject) => {
    let remaining = busy.length;
    for (const lane of busy) {
      lane.after(() => {
        remaining -= 1;
        if (remaining !== 0) return unblock.promise;
        turnsRunningV1.set(root, (turnsRunningV1.get(root) ?? 0) + 1);
        const done = Promise.resolve().then(run).finally(() => turnsRunningV1.set(root, turnsRunningV1.get(root)! - 1));
        void done.finally(unblock.resolve).then(resolve, reject);
        return done;
      });
    }
  });
}

/** ✋️ Runs after the owned presses and gestures settle; an optional signal cancels the wait before work starts. */
export function runAfterReleaseV1<T>(root: object, run: () => Promise<T>, signal?: AbortSignal): Promise<T> {
  const wait = (ready: () => Promise<T>): Promise<T> => {
    if (signal?.aborted) return Promise.reject(signal.reason);
    const held = [
      ...[...(gestureLanesV1.get(root) ?? [])].flatMap(reference => reference.deref()?.held?.() ?? []),
      ...[...(heldReleaseSourcesV1.get(root) ?? [])].flatMap(source => source() ?? []),
    ];
    return held.length === 0 ? runAfterGestureLanesV1(root, ready) : Promise.all(held).then(() => wait(ready));
  };
  if (!signal) return wait(run);
  if (signal.aborted) return Promise.reject(signal.reason);
  const outcome = Promise.withResolvers<T>();
  const abort = () => outcome.reject(signal.reason);
  const detach = () => signal.removeEventListener("abort", abort);
  signal.addEventListener("abort", abort, { once: true });
  const start = () => {
    signal.throwIfAborted();
    detach();
    return run();
  };
  void Promise.resolve().then(() => wait(start)).then(outcome.resolve, outcome.reject).finally(detach);
  return outcome.promise;
}

/** 💾️ Settles input before a document snapshot unless the caller already owns its running gesture turn. */
export async function awaitSnapshotGestureReleaseV1(root: object, signal: AbortSignal): Promise<void> {
  signal.throwIfAborted();
  if (!gestureTurnRunningV1(root)) await runAfterReleaseV1(root, async () => {}, signal);
  signal.throwIfAborted();
}
//#endregion 🖱️GestureSampleLane

//#region 🔐️IdentitySettle
/** 🔐️ What the input funnel knows about the hub session when a user input arrives. */
export type HubIdentityGateV1 = Readonly<{ capabilityHeld: boolean; identityKnown: boolean; refused: boolean; offline: boolean }>;

/** 🔐️ The longest a user input waits for a just-granted hub session's identity before it is dispatched anyway. The
 * shell learns who signed in from the session port's `me` about 2 s after the hub chrome shows the session (measured
 * live, ticket 26/09/23 S18 §14b); until then every identity-bound guest action answers
 * `s.home.session-identity-required` — the human's first "Create space" right after signing in was refused. */
export const INPUT_IDENTITY_SETTLE_BOUND_MS_V1 = 5_000;

/** 🔐️ Whether a user input must wait for the held session's identity: the hub granted a session the shell has not
 * resolved to a human yet. A refused session and a shortage (an unreachable hub keeps the last identity and never
 * blocks the shell) do not wait; neither does a shell without a session. */
export function inputAwaitsHubIdentityV1(gate: HubIdentityGateV1): boolean {
  return gate.capabilityHeld && !gate.identityKnown && !gate.refused && !gate.offline;
}

/** 🔐️ The one-shot signal the funnel waits on: `settle()` wakes every waiter (the identity arrived, or the session is
 * gone); a waiter also wakes at its bound or when its signal aborts — an input is delayed, never held forever. */
export type HubIdentitySettleV1 = Readonly<{
  settle: () => void;
  wait: (boundMs: number, signal?: AbortSignal) => Promise<"settled" | "bounded" | "cancelled">;
  waiting: () => number;
}>;

export function createHubIdentitySettleV1(setTimer: (run: () => void, ms: number) => unknown = (run, ms) => setTimeout(run, ms), clearTimer: (handle: unknown) => void = (handle) => clearTimeout(handle as ReturnType<typeof setTimeout>)): HubIdentitySettleV1 {
  const waiters = new Set<(outcome: "settled" | "bounded" | "cancelled") => void>();
  return {
    settle: () => {
      const woken = [...waiters];
      waiters.clear();
      for (const wake of woken) wake("settled");
    },
    wait: (boundMs, signal) =>
      new Promise((resolve) => {
        if (signal?.aborted) return resolve("cancelled");
        const finish = (outcome: "settled" | "bounded" | "cancelled") => {
          if (!waiters.delete(finish) && outcome !== "settled") return;
          clearTimer(timer);
          signal?.removeEventListener("abort", onAbort);
          resolve(outcome);
        };
        const onAbort = () => finish("cancelled");
        const timer = setTimer(() => finish("bounded"), Math.max(0, boundMs));
        signal?.addEventListener("abort", onAbort, { once: true });
        waiters.add(finish);
      }),
    waiting: () => waiters.size,
  };
}

/** 🔐️ The notice a user input shows while it waits for the sign-in to finish (en + de). */
export const INPUT_IDENTITY_SETTLE_LABEL_V1: InputRefusalLabelV1 = { en: "Finishing sign-in — your input follows in a moment.", de: "Die Anmeldung wird abgeschlossen – Ihre Eingabe folgt gleich." };
export function inputIdentitySettleNoticeTextV1(locale: string): string {
  return localizedLabelTextV1(INPUT_IDENTITY_SETTLE_LABEL_V1, locale);
}
//#endregion 🔐️IdentitySettle

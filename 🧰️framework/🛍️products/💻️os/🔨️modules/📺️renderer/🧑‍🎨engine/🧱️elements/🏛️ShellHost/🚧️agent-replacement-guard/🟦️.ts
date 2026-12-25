/** 🚧️ Holds back a whole-document replacement that an agent's dispatch causes until a human approved exactly that run.
 * The gate follows the cause, not the call: the dispatch's input sequence, every follow-up input it causes and every
 * typed operation it starts carry it, so a completion or a picked file that arrives late is still held, and what a
 * person triggers never is. An approved run applies one replacement; a held one is dropped, never applied later. */
import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";
import type { InputLedgerV1, ShellInputActionV1, InputLedgerEntryV1 } from "../🎯️input-ledger/🟦️.ts";

export type AgentFollowUpStateV1 = "running" | "applied" | "held" | "refused";
/** 📣️ `reportedFinal` is told once when this run is held after its caller already heard its final outcome. */
export type AgentDispatchV1 = Readonly<{ refused: () => boolean; state: () => AgentFollowUpStateV1; reportedFinal: (late: () => void) => void }>;
/** ⏳️ `key` names verb, instance and arguments; `expectsLoad` says the preview announced a replacement; `holdMs` is how long a held run waits for an approval. */
export type AgentDispatchOptionsV1 = Readonly<{ key?: string; expectsLoad?: boolean; holdMs?: number }>;

type Cause = { readonly approved: boolean; readonly key: string | undefined; readonly expectsLoad: boolean; readonly holdMs: number; refused: boolean; loaded: boolean; failed: boolean; open: number; late?: () => void };

/** ⌛️ The life of an approval handle in the gateway (`HandleKind::Approval`). */
export const AGENT_REPLACEMENT_HOLD_MS = 10 * 60 * 1000;
const RETAINED = 512;
const declared = new WeakMap<object, Cause>();
const causes = new Map<number, Cause>();
const operations = new Map<string, { readonly inputSeq: number; settled: boolean }>();
const holds = new Map<string, ReturnType<typeof setTimeout>>();
let shells = 0;

/** 🔢️ The first input sequence of one more shell: causes are kept by sequence, so two shells of one page never share one. */
export function claimShellInputSequenceBaseV1(): number {
  return shells++ * 2 ** 32;
}

const key = (pluginId: string, instanceId: number, operation: bigint): string => `${pluginId}:${instanceId}:${operation}`;

function retain<Key, Value>(map: Map<Key, Value>, entry: Key, value: Value): void {
  map.set(entry, value);
  if (map.size > RETAINED) map.delete(map.keys().next().value as Key);
}

export function declareAgentDispatchV1(args: object, approved: boolean, options: AgentDispatchOptionsV1 = {}): AgentDispatchV1 {
  const cause: Cause = { approved, key: options.key, expectsLoad: options.expectsLoad === true, holdMs: options.holdMs ?? AGENT_REPLACEMENT_HOLD_MS, refused: false, loaded: false, failed: false, open: 0 };
  declared.set(args, cause);
  if (approved && options.key !== undefined) {
    clearTimeout(holds.get(options.key));
    holds.delete(options.key);
  }
  return {
    refused: () => cause.refused,
    reportedFinal: (late) => {
      cause.late = late;
    },
    state: () => (cause.refused ? "held" : cause.loaded ? "applied" : cause.failed ? "refused" : cause.open > 0 || cause.expectsLoad ? "running" : "applied"),
  };
}

export function noteShellInputCauseV1(provenance: Readonly<{ inputSeq: number; origin: string; causedBy: number | null }>, args: unknown): void {
  const own = provenance.origin === "agent" && typeof args === "object" && args !== null ? declared.get(args) : undefined;
  const cause = own ?? (provenance.causedBy === null ? undefined : causes.get(provenance.causedBy));
  if (cause) retain(causes, provenance.inputSeq, cause);
}

/** 📥️ Issues one shell input and records what caused it: the only way an input enters the shell's ledger. */
export function issueShellInputV1(ledger: Pick<InputLedgerV1, "issue">, requested: ShellInputActionV1, defaults?: Parameters<InputLedgerV1["issue"]>[1]): InputLedgerEntryV1 {
  const entry = ledger.issue(requested, defaults);
  noteShellInputCauseV1(entry.provenance, requested.args);
  return entry;
}

/** 📂️ Keeps a dispatch open while something of it, such as a file dialog, is still unanswered. */
export function openAgentWorkV1(inputSeq: number | null): () => void {
  const cause = inputSeq === null ? undefined : causes.get(inputSeq);
  if (!cause) return () => {};
  cause.open += 1;
  let closed = false;
  return () => {
    if (!closed) cause.open -= 1;
    closed = true;
  };
}

export function noteShellOperationCauseV1(pluginId: string, instanceId: number, operation: bigint, inputSeq: number | null): void {
  if (inputSeq === null) return;
  const entry = key(pluginId, instanceId, operation);
  const cause = causes.get(inputSeq);
  if (!cause) operations.delete(entry);
  else if (operations.get(entry)?.inputSeq !== inputSeq) {
    cause.open += 1;
    retain(operations, entry, { inputSeq, settled: false });
  }
}

/** 🏁️ Ends one typed operation; its later effects stay attributed to the input that started it. */
export function settleShellOperationCauseV1(pluginId: string, instanceId: number, operation: bigint, failed: boolean): void {
  const started = operations.get(key(pluginId, instanceId, operation));
  const cause = started && causes.get(started.inputSeq);
  if (!started || started.settled || !cause) return;
  started.settled = true;
  cause.open -= 1;
  cause.failed ||= failed;
}

export function shellOperationCauseV1(pluginId: string, instanceId: number, operation: bigint): number | undefined {
  return operations.get(key(pluginId, instanceId, operation))?.inputSeq;
}

/** 🚧️ Whether this effect batch is held. `expired` runs when a held run got no approval in time. */
export function refusesAgentReplacementV1(pluginId: string, instanceId: number, inputSeq: number | null, operation: bigint | undefined, effects: readonly unknown[], expired?: () => void): boolean {
  const loads = effects.filter((effect): effect is Readonly<{ operationOrigin?: Readonly<{ operation: bigint }> }> => typeof effect === "object" && effect !== null && "loadDocument" in effect);
  if (loads.length === 0) return false;
  const origins = [operation, ...loads.map((load) => load.operationOrigin?.operation)];
  const started = origins.map((origin) => (origin === undefined ? undefined : shellOperationCauseV1(pluginId, instanceId, origin))).find((found) => found !== undefined);
  const cause = [inputSeq ?? undefined, started].map((seq) => (seq === undefined ? undefined : causes.get(seq))).find((found) => found !== undefined);
  if (!cause) return false;
  if (cause.approved && !cause.loaded) {
    cause.loaded = true;
    return false;
  }
  cause.refused = true;
  cause.late?.();
  cause.late = undefined;
  if (expired && cause.key !== undefined && !holds.has(cause.key)) {
    const held = cause.key;
    holds.set(held, setTimeout(() => {
      holds.delete(held);
      expired();
    }, cause.holdMs));
  }
  return true;
}

/** ⏱️ How long a shell command waits for the run it started; the gateway waits 4 seconds for the answer. */
export const AGENT_COMMAND_ANSWER_MS = 3_000;

/** ⛩️ The answer to a shell command that started `run`: held for an approval, refused, or `null` once applied or still open. */
export async function agentDispatchAnswerV1(run: AgentDispatchV1, outcome: PromiseLike<Readonly<{ kind: string; reason?: string }>>, limitMs = AGENT_COMMAND_ANSWER_MS): Promise<string | null> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const limit = new Promise<null>((resolve) => {
    timer = setTimeout(resolve, limitMs, null);
  });
  const settled = await Promise.race([Promise.resolve(outcome).catch((error: unknown) => ({ kind: "refused", reason: String(error) })), limit]);
  clearTimeout(timer);
  if (run.refused()) return "approval.required: this command replaces the whole document; nothing was applied — dieser Befehl ersetzt das ganze Dokument; nichts wurde angewendet";
  return settled?.kind === "refused" ? `shell.failed: ${settled.reason ?? "refused"}` : null;
}

/** 🚪️ Whether a shell verb loads a document itself, outside the guest's effects. */
export function loadsOutsideEffectsV1(controllerId: string, verb: string): boolean {
  return verb === "openArtifactFile" || verb === "importArtifactDocument" || (controllerId === "framework.sync" && verb === "attach");
}

/** 🛂️ The same gate for a load the shell runs itself. */
export function refusesAgentDirectLoadV1(pluginId: string, instanceId: number, inputSeq: number | null, expired?: () => void): boolean {
  return refusesAgentReplacementV1(pluginId, instanceId, inputSeq, undefined, [{ loadDocument: null }], expired);
}

export function agentReplacementHeldTextV1(locale: string): string {
  return localizedLabelTextV1({ en: "Not loaded: an agent's action would replace the document and its history for good, and nobody approved that.", de: "Nicht geladen: Eine Aktion eines Agenten würde das Dokument samt Verlauf unwiderruflich ersetzen und wurde dafür nicht genehmigt." }, locale);
}

export function agentReplacementExpiredTextV1(locale: string): string {
  return localizedLabelTextV1({ en: "The approval expired: the document was not replaced.", de: "Die Genehmigung ist abgelaufen: Das Dokument wurde nicht ersetzt." }, locale);
}

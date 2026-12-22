/** 🚧️ Holds back a whole-document replacement that an agent's dispatch causes until a human approved exactly that run.
 * The gate follows the cause, not the call: the dispatch's input sequence, every follow-up input it causes and every
 * typed operation it starts carry it, so a completion or a picked file that arrives late is still held, and what a
 * person triggers never is. */
export type AgentDispatchV1 = Readonly<{ refused: () => boolean }>;

type Cause = { readonly approved: boolean; refused: boolean };

const RETAINED = 512;
const declared = new WeakMap<object, Cause>();
const causes = new Map<number, Cause>();
const operations = new Map<string, number>();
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

export function declareAgentDispatchV1(args: object, approved: boolean): AgentDispatchV1 {
  const cause = { approved, refused: false };
  declared.set(args, cause);
  return { refused: () => cause.refused };
}

export function noteShellInputCauseV1(provenance: Readonly<{ inputSeq: number; origin: string; causedBy: number | null }>, args: unknown): void {
  const own = provenance.origin === "agent" && typeof args === "object" && args !== null ? declared.get(args) : undefined;
  const cause = own ?? (provenance.causedBy === null ? undefined : causes.get(provenance.causedBy));
  if (cause) retain(causes, provenance.inputSeq, cause);
}

export function noteShellOperationCauseV1(pluginId: string, instanceId: number, operation: bigint, inputSeq: number | null): void {
  if (inputSeq === null) return;
  if (causes.has(inputSeq)) retain(operations, key(pluginId, instanceId, operation), inputSeq);
  else operations.delete(key(pluginId, instanceId, operation));
}

export function shellOperationCauseV1(pluginId: string, instanceId: number, operation: bigint): number | undefined {
  return operations.get(key(pluginId, instanceId, operation));
}

export function refusesAgentReplacementV1(pluginId: string, instanceId: number, inputSeq: number | null, operation: bigint | undefined, effects: readonly unknown[]): boolean {
  const loads = effects.filter((effect): effect is Readonly<{ operationOrigin?: Readonly<{ operation: bigint }> }> => typeof effect === "object" && effect !== null && "loadDocument" in effect);
  if (loads.length === 0) return false;
  const origins = [operation, ...loads.map((load) => load.operationOrigin?.operation)];
  const started = origins.map((origin) => (origin === undefined ? undefined : shellOperationCauseV1(pluginId, instanceId, origin))).find((found) => found !== undefined);
  const cause = [inputSeq ?? undefined, started].map((seq) => (seq === undefined ? undefined : causes.get(seq))).find((found) => found !== undefined);
  if (!cause || cause.approved) return false;
  cause.refused = true;
  return true;
}

export function agentReplacementHeldTextV1(locale: string): string {
  return locale.startsWith("de")
    ? "Nicht geladen: Eine Aktion eines Agenten würde das Dokument samt Verlauf unwiderruflich ersetzen und wurde dafür nicht genehmigt."
    : "Not loaded: an agent's action would replace the document and its history for good, and nobody approved that.";
}

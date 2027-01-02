/** 📚️ Sends one picked file to a guest as 64 KiB natural source pages, up to 16 per turn and no more than one above what the guest last took, going on from its cumulative receipt; at most two read chunks are in memory. */
import { type ShardCommandIngressPage, type ShardEventEnvelope, type ShardNaturalSourceDeclaration } from "@semio-tech/framework/actor/shard-client/wire";
import { readBlobSliceV1 } from "../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/📖️bounded-blob.ts";

export const NATURAL_SOURCE_COMMAND_KIND = 241;
export const NATURAL_SOURCE_PAGE_BYTES = 65_536;
export const NATURAL_SOURCE_PAGES_PER_TURN = 16;
export const NATURAL_SOURCE_TRANSPORT_MAXIMUM_BYTES = 512 * 1024 * 1024;
export const NATURAL_SOURCE_READ_CHUNK_BYTES = NATURAL_SOURCE_PAGES_PER_TURN * NATURAL_SOURCE_PAGE_BYTES;
const RECEIPT_DEADLINE_MS = 300_000;
const COMPLETION_DEADLINE_MS = 3_600_000;

export type NaturalSourceFileV1 = Readonly<{ size: number; slice: (start: number, end: number) => Pick<Blob, "arrayBuffer"> }>;
export type NaturalSourceControlV1 = Readonly<{ signal: AbortSignal; progress: (completed: number, total: number | null) => void; notice?: (packed: Uint8Array) => void }>;
export type NaturalSourceActionV1 = Readonly<{ id: string; args: Uint8Array }>;
export type NaturalSourceCrossingV1 = Readonly<{ events: readonly ShardEventEnvelope[]; page?: ShardCommandIngressPage }>;
export type NaturalSourceIngressV1 = Readonly<{ tag?: string; val?: unknown }> | undefined;
export type NaturalSourceReasonV1 = "file-changed" | "stale" | "refused" | "stalled" | "foreign-ack" | "extent" | "unconfirmed-retirement" | "unconfirmed-publication";

export class NaturalSourceErrorV1 extends Error {
  constructor(reason: NaturalSourceReasonV1, options?: ErrorOptions & { readonly fault?: Uint8Array }) {
    super(`natural-source.${reason}`, options);
    this.reason = reason;
    this.fault = options?.fault;
    this.name = "NaturalSourceErrorV1";
  }
  readonly reason: NaturalSourceReasonV1;
  /** 🧯️ The guest's packed notice on a refusal, when it sends one. */
  readonly fault?: Uint8Array;
}

export type NaturalSourcePortV1 = Readonly<{
  cross: (crossing: NaturalSourceCrossingV1) => Promise<NaturalSourceIngressV1>;
  yieldTurn: () => Promise<void>;
  now: () => number;
  /** 🎟️ A receipt another turn of the instance took from the guest since the last crossing. */
  kept?: () => NaturalSourceIngressV1;
  /** 🚫️ Confirms that this exact prepare crossing was rejected before the guest could receive it. */
  prepareRejected?: (error: unknown) => boolean;
}>;

export type NaturalSourceTransferV1 = Readonly<{
  instanceId: number;
  seq: bigint;
  declaration: ShardNaturalSourceDeclaration;
  action?: NaturalSourceActionV1;
  file: NaturalSourceFileV1;
  signal: AbortSignal;
  /** 📊️ Reports admitted bytes, then `(0, null)` while the guest processes the completed transfer. */
  progress: (completed: number, total: number | null) => void;
  /** 📢️ The guest's packed notice about a file it took. */
  notice?: (packed: Uint8Array) => void;
}>;

/** 📖️ The pages of `file` in order, reading one chunk at a time; a file that can no longer be read as picked is `file-changed`. */
export async function* naturalSourcePagesV1(file: NaturalSourceFileV1, signal: AbortSignal): AsyncGenerator<Uint8Array> {
  for (let offset = 0; offset < file.size; offset += NATURAL_SOURCE_READ_CHUNK_BYTES) {
    signal.throwIfAborted();
    const length = Math.min(NATURAL_SOURCE_READ_CHUNK_BYTES, file.size - offset);
    let chunk: Uint8Array;
    try {
      chunk = new Uint8Array(await readBlobSliceV1(file.slice(offset, offset + length), signal));
    } catch (error) {
      signal.throwIfAborted();
      throw new NaturalSourceErrorV1("file-changed", { cause: error });
    }
    if (chunk.byteLength !== length) throw new NaturalSourceErrorV1("file-changed");
    for (let at = 0; at < length; at += NATURAL_SOURCE_PAGE_BYTES) {
      signal.throwIfAborted();
      yield chunk.subarray(at, Math.min(at + NATURAL_SOURCE_PAGE_BYTES, length));
    }
  }
}

type Phase = "prepare" | "begin" | "page" | "complete" | "cancel";
type Loan = Readonly<{ operationId: string; generation: string; instanceId: number }>;
type Receipt = "retry" | "pending" | "accepted" | "stale" | "refused";
const RECEIPT_RESULTS: ReadonlySet<Receipt> = new Set(["retry", "pending", "accepted", "stale", "refused"]);

/** 🎛️ Drives prepare, begin, every page and complete; answers `unsupported` when the guest refuses to prepare, throws the signal's reason on abort and cancels the guest's loan on every unfinished end. */
export async function streamNaturalSourceV1(transfer: NaturalSourceTransferV1, port: NaturalSourcePortV1): Promise<"completed" | "unsupported"> {
  const { instanceId, seq, declaration, action, file, signal, progress, notice } = transfer;
  const extent = file.size;
  if (!Number.isSafeInteger(extent) || extent < 1 || extent > NATURAL_SOURCE_TRANSPORT_MAXIMUM_BYTES) throw new NaturalSourceErrorV1("extent");
  const owner = BigInt(instanceId);
  let loan: Loan | undefined;
  let prepareOutstanding = false;
  let told: Uint8Array | undefined;
  let taken = false;

  const cursor = (pageIndex: number) => ({
    owner, generation: BigInt(`0x${loan!.generation}`), commandIndex: 0, commandCount: 1, instance: instanceId, seq,
    kind: NATURAL_SOURCE_COMMAND_KIND, pageIndex, pageCount: Math.ceil(extent / NATURAL_SOURCE_PAGE_BYTES), itemCount: 1, metadata: extent,
  });
  const offer = (phase: Exclude<Phase, "page">): NaturalSourceCrossingV1 => {
    if (phase === "prepare") return { events: [{ kind: "natural-source-prepare", payload: { instanceId, seq, declaration, extent, ...(action ? { action } : {}) } }] };
    return { events: [{ kind: "natural-source-control", payload: { loan, owner, seq, kind: NATURAL_SOURCE_COMMAND_KIND, extent, control: phase } }] };
  };
  const staged = (window: readonly Uint8Array[], first: number): NaturalSourceCrossingV1 => {
    const [head, ...following] = window.map((page, at) => ({ cursor: cursor(first + at), bytes: page.slice() }));
    return { events: [], page: { ...head!, following } };
  };
  const receipt = (ingress: NaturalSourceIngressV1, phase: Phase, first = 0, count = 0): Readonly<{ result: Receipt; pageIndex: number }> | undefined => {
    if (ingress?.tag === "natural-source-ack") {
      if (!ingress.val || typeof ingress.val !== "object") throw new NaturalSourceErrorV1("foreign-ack");
      const ack = ingress.val as { loan?: Loan; owner: bigint; seq: bigint; kind: number; extent: number; phase: Phase; pageIndex?: number; result: Receipt; notice?: Uint8Array };
      const index = ack.pageIndex ?? -1;
      if (!RECEIPT_RESULTS.has(ack.result) || !Number.isSafeInteger(index) || index < -1) throw new NaturalSourceErrorV1("foreign-ack");
      const completedWhileCancelling = phase === "cancel" && ack.phase === "complete" && ack.result === "accepted";
      if (phase === "cancel" && ack.phase !== "cancel" && !completedWhileCancelling) return undefined;
      const misplaced = phase !== "page" ? index !== -1 : (ack.result === "accepted" || ack.result === "pending") && (index < first || index >= first + count);
      if (ack.owner !== owner || ack.seq !== seq || ack.kind !== NATURAL_SOURCE_COMMAND_KIND || ack.extent !== extent || (!completedWhileCancelling && ack.phase !== phase) || misplaced) throw new NaturalSourceErrorV1("foreign-ack");
      if (phase !== "prepare") {
        if (!ack.loan || ack.loan.operationId !== loan!.operationId || ack.loan.generation !== loan!.generation || ack.loan.instanceId !== instanceId) throw new NaturalSourceErrorV1("foreign-ack");
      } else if (ack.loan) {
        if (ack.loan.instanceId !== instanceId || !/^[0-9a-f]{16}$/u.test(ack.loan.generation)) throw new NaturalSourceErrorV1("foreign-ack");
        loan = ack.loan;
      } else if (ack.result !== "retry" && ack.result !== "refused" && ack.result !== "stale") throw new NaturalSourceErrorV1("foreign-ack");
      if (ack.notice) told = ack.notice;
      if (completedWhileCancelling) {
        taken = true;
        return { result: "stale", pageIndex: index };
      }
      return { result: ack.result, pageIndex: index };
    }
    return ingress?.tag === "backpressure" && phase === "page" ? { result: "retry", pageIndex: -1 } : undefined;
  };
  const guard = (phase: Phase, deadline: number): void => {
    if (phase !== "cancel" && !(phase === "prepare" && prepareOutstanding)) signal.throwIfAborted();
    if (port.now() >= deadline) throw new NaturalSourceErrorV1("stalled");
  };
  const wake = (): NaturalSourceCrossingV1 => ({ events: [{ kind: "wake", payload: null }] });
  const cross = async (phase: Exclude<Phase, "page">): Promise<Receipt> => {
    const deadline = port.now() + (phase === "complete" ? COMPLETION_DEADLINE_MS : RECEIPT_DEADLINE_MS);
    let offering = true;
    for (;;) {
      const kept = port.kept?.();
      if (kept === undefined) {
        guard(phase, deadline);
        if (phase === "prepare" && offering) prepareOutstanding = true;
      }
      let ingress = kept;
      if (ingress === undefined) {
        try { ingress = await port.cross(offering ? offer(phase) : wake()); }
        catch (error) {
          if (phase === "prepare" && offering && port.prepareRejected?.(error)) prepareOutstanding = false;
          throw error;
        }
      }
      const answer = receipt(ingress, phase)?.result;
      if (phase === "prepare" && (loan || answer === "retry" || answer === "refused" || answer === "stale")) prepareOutstanding = false;
      if (kept !== undefined && answer === undefined) continue;
      if (answer === "accepted" || (answer === "stale" && phase === "cancel")) return answer;
      if (answer === "refused" && phase === "prepare") return answer;
      if (answer === "refused" || answer === "stale") throw new NaturalSourceErrorV1(answer, { fault: told });
      offering = answer === "retry";
      await port.yieldTurn();
    }
  };
  /** 🎟️ Stages the pages from `first` until the guest has taken at least one and answers how many; a staging turn without a receipt took nothing. */
  const admit = async (window: readonly Uint8Array[], first: number): Promise<number> => {
    const deadline = port.now() + RECEIPT_DEADLINE_MS;
    let offering = true;
    for (;;) {
      const kept = port.kept?.();
      if (kept === undefined) guard("page", deadline);
      const answer = receipt(kept ?? await port.cross(offering ? staged(window, first) : wake()), "page", first, window.length);
      if (answer?.result === "accepted") return answer.pageIndex - first + 1;
      if (answer?.result === "refused" || answer?.result === "stale") throw new NaturalSourceErrorV1(answer.result, { fault: told });
      offering = answer?.result === "retry" || (offering && answer === undefined);
      await port.yieldTurn();
    }
  };

  let completed = false;
  try {
    if ((await cross("prepare")) !== "accepted") return "unsupported";
    await cross("begin");
    progress(0, extent);
    const pages = naturalSourcePagesV1(file, signal);
    const window: Uint8Array[] = [];
    let index = 0;
    let done = 0;
    let offered = NATURAL_SOURCE_PAGES_PER_TURN;
    for (;;) {
      while (window.length < NATURAL_SOURCE_PAGES_PER_TURN) {
        const next = await pages.next();
        if (next.done) break;
        window.push(next.value);
      }
      if (window.length === 0) break;
      const stagedPages = window.slice(0, offered);
      const taken = window.splice(0, await admit(stagedPages, index));
      offered = Math.min(NATURAL_SOURCE_PAGES_PER_TURN, taken.length < stagedPages.length ? taken.length + 1 : offered * 2);
      index += taken.length;
      done += taken.reduce((bytes, page) => bytes + page.byteLength, 0);
      progress(done, extent);
      await port.yieldTurn();
    }
    progress(0, null);
    await cross("complete");
    completed = true;
    if (told) notice?.(told);
    return "completed";
  } catch (error) {
    if (completed) throw error;
    if (!loan) {
      if (prepareOutstanding) throw new NaturalSourceErrorV1("unconfirmed-retirement", { cause: error });
      throw error;
    }
    try {
      await cross("cancel");
    } catch (failure) {
      throw new NaturalSourceErrorV1("unconfirmed-retirement", { cause: new AggregateError([error, failure]), fault: told });
    }
    if (!taken || !action) throw error;
    if (told) notice?.(told);
    return "completed";
  }
}

export type RecoveryRef = Readonly<{ sessionId: string; sourceId: string; generation: string }>;
export type RecoveryBatch = Readonly<{ id: string; commands: readonly unknown[] }>;
export type RecoverySeed = Readonly<{
  version: 1;
  source: Blob;
  filename: string;
  edition: "IFC4X3_ADD2" | "IFC4" | "IFC2X3";
  commands: readonly unknown[];
}>;
export type RecoveryReceipt = Readonly<{ head: number; batchId: string }>;
export type RecoveryState = "pending" | "saved" | "failed" | "limited" | "captureFailed";
export interface RecoveryWriter {
  appendRecovery(ref: RecoveryRef, head: number | null, batch: RecoveryBatch, seed: RecoverySeed | undefined, signal: AbortSignal): Promise<RecoveryReceipt>;
  readRecoveryBatch(ref: RecoveryRef, batchId: string): Promise<RecoveryReceipt | undefined>;
  discardRecovery(ref: RecoveryRef, head: number): Promise<void>;
}
export type RecoveryRecorderOptions = Readonly<{
  writer: RecoveryWriter;
  ref: RecoveryRef;
  seed: RecoverySeed;
  nextId: () => string;
  announce: (state: RecoveryState) => void;
  maxCommands: number;
  maxBatch: number;
}>;

/** 📒 Coalesce accepted IFC commands while fencing every durable acknowledgement to its original writer. */
export class RecoveryRecorder {
  readonly #options: Omit<RecoveryRecorderOptions, "seed">;
  readonly #writes = new AbortController();
  #seed: RecoverySeed | undefined;
  #head: number | null = null;
  #received: number;
  #queued: unknown[] = [];
  #batch?: RecoveryBatch;
  #pump?: Promise<void>;
  #retirement?: Promise<void>;
  #state?: RecoveryState;
  #failed = false;
  #boundary?: "limited" | "captureFailed";
  #closed = false;

  constructor(options: RecoveryRecorderOptions) {
    const { seed, ...binding } = options;
    if (!Number.isSafeInteger(binding.maxCommands) || binding.maxCommands < 1 ||
        !Number.isSafeInteger(binding.maxBatch) || binding.maxBatch < 1 ||
        seed.commands.length > binding.maxCommands) throw new RangeError("Invalid IFC recovery limits");
    this.#options = binding;
    this.#seed = seed;
    this.#received = seed.commands.length;
  }

  record(command: unknown): void {
    if (this.#closed || this.#boundary) return;
    if (this.#received >= this.#options.maxCommands) {
      this.#endCapture("limited");
      return;
    }
    let snapshot: unknown;
    try { snapshot = structuredClone(command); }
    catch {
      this.#endCapture("captureFailed");
      return;
    }
    this.#received++;
    this.#queued.push(snapshot);
    if (!this.#failed) this.#start();
  }

  retry(): void {
    if (this.#closed || !this.#failed) return;
    this.#failed = false;
    this.#start();
  }

  /** 🧹 Retire this writer and discard only the head it personally acknowledged. */
  retire(): Promise<void> {
    if (!this.#retirement) {
      this.#closed = true;
      this.#queued.length = 0;
      this.#writes.abort();
      this.#retirement = this.#discard();
    }
    return this.#retirement;
  }

  async #discard(): Promise<void> {
    await this.#pump;
    this.#batch = undefined;
    this.#seed = undefined;
    if (this.#head !== null) await this.#options.writer.discardRecovery(this.#options.ref, this.#head);
  }

  #endCapture(state: "limited" | "captureFailed"): void {
    this.#boundary = state;
    if (!this.#failed) this.#announce(state);
  }

  #announce(state: RecoveryState): void {
    if (this.#state === state || this.#closed) return;
    this.#state = state;
    this.#options.announce(state);
  }

  #start(): void {
    if (this.#pump) return;
    this.#pump = Promise.resolve().then(() => this.#drain()).finally(() => {
      this.#pump = undefined;
      if (!this.#closed && !this.#failed && (this.#batch || this.#queued.length)) this.#start();
    });
    this.#announce(this.#boundary ?? "pending");
  }

  async #drain(): Promise<void> {
    const { writer, ref, maxBatch, nextId } = this.#options;
    while (!this.#closed && (this.#batch || this.#queued.length)) {
      const batch = this.#batch ??= { id: nextId(), commands: this.#queued.splice(0, maxBatch) };
      const expected = (this.#head ?? this.#seed!.commands.length) + batch.commands.length;
      let receipt: RecoveryReceipt | undefined;
      try {
        receipt = await writer.appendRecovery(ref, this.#head, batch, this.#seed, this.#writes.signal);
      } catch {
        try { receipt = await writer.readRecoveryBatch(ref, batch.id); }
        catch { receipt = undefined; }
      }
      if (receipt?.head !== expected || receipt.batchId !== batch.id) {
        this.#failed = true;
        this.#announce("failed");
        return;
      }
      this.#head = receipt.head;
      this.#batch = undefined;
      this.#seed = undefined;
    }
    this.#announce(this.#boundary ?? "saved");
  }
}

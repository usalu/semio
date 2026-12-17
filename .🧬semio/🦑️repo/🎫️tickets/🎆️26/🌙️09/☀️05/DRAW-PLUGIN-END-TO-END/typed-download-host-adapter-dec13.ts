export type TypedDownloadOrigin = Readonly<{ receiver: number; operation: bigint; generation: bigint; sequence: number; attempt: number }>;
export type TypedDownloadRead = { readonly tag: "chunk"; readonly val: Uint8Array } | { readonly tag: "complete" | "pending" | "unknown" };
export type TypedDownloadRetirement = "accepted" | "pending" | "unknown";
export type TypedDownloadPort = Readonly<{
  read: (origin: TypedDownloadOrigin) => Promise<TypedDownloadRead>;
  retire: (origin: TypedDownloadOrigin) => Promise<TypedDownloadRetirement>;
  drive: () => Promise<void>;
}>;

export type TypedDownloadReceipt<T> = Readonly<{ outcome: T; refusal: unknown | null | undefined }>;

/** 🧾 Converts funded native receipts into the host port without interpreting a refusal as custody. */
export function typedDownloadPortFromFundedCalls(calls: Readonly<{
  read: (origin: TypedDownloadOrigin) => Promise<TypedDownloadReceipt<TypedDownloadRead>>;
  retire: (origin: TypedDownloadOrigin) => Promise<TypedDownloadReceipt<TypedDownloadRetirement>>;
  drive: () => Promise<void>;
}>): TypedDownloadPort {
  const admit = <T>(receipt: TypedDownloadReceipt<T>): T => {
    const refusal = receipt.refusal;
    if (refusal != null && !(typeof refusal === "object" && "tag" in refusal && refusal.tag === "none")) throw new Error("typed-download-native-refusal", { cause: refusal });
    return receipt.outcome;
  };
  return { read: async origin => admit(await calls.read(origin)), retire: async origin => admit(await calls.retire(origin)), drive: calls.drive };
}

/** 🧹 Retains failed transfers until the same port accepts custody or declares the exact token unknown. */
export class TypedDownloadRetirementOwner {
  private readonly pending = new Map<TypedDownloadPort, Map<string, { origin: TypedDownloadOrigin; phase: "retire" | "drive" }>>();
  private running: Promise<void> | undefined;
  private key(origin: TypedDownloadOrigin): string { return `${origin.receiver}/${origin.operation}/${origin.generation}/${origin.sequence}/${origin.attempt}`; }
  retain(origin: TypedDownloadOrigin, port: TypedDownloadPort): void {
    let entries = this.pending.get(port);
    if (!entries) { entries = new Map(); this.pending.set(port, entries); }
    const key = this.key(origin);
    if (!entries.has(key)) entries.set(key, { origin: Object.freeze({ ...origin }), phase: "retire" });
  }
  retainDrive(origin: TypedDownloadOrigin, port: TypedDownloadPort): void {
    this.retain(origin, port);
    this.pending.get(port)!.get(this.key(origin))!.phase = "drive";
  }
  get size(): number { let count = 0; for (const entries of this.pending.values()) count += entries.size; return count; }
  retry(): Promise<void> {
    if (this.running) return this.running;
    const run = async () => {
      for (const [port, entries] of this.pending) {
        for (const [key, entry] of entries) {
          try {
            if (entry.phase === "retire") {
              const result = await port.retire(entry.origin);
              if (result !== "accepted" && result !== "unknown") continue;
              entry.phase = "drive";
            }
            await port.drive();
            entries.delete(key);
          } catch { continue; }
        }
        if (entries.size === 0) this.pending.delete(port);
      }
    };
    this.running = run().finally(() => { this.running = undefined; });
    return this.running;
  }
}

/** 🌊 Streams the exact typed result and transfers unfinished custody on every failure. */
export async function drainTypedDownload(
  filename: string, mimeType: string, encoding: SegmentedDownloadEncoding, origin: TypedDownloadOrigin,
  port: TypedDownloadPort, retirement: TypedDownloadRetirementOwner,
  options: { readonly signal?: AbortSignal; readonly sinkFactory?: SegmentedDownloadSinkFactory; readonly maximumBytes?: number; readonly pendingLimit?: number } = {},
): Promise<void> {
  const captured = Object.freeze({ ...origin });
  let sink: SegmentedDownloadSink | undefined, eof = false, sourceBytes = 0, taken = 0, tail = "", pending = 0;
  try {
    const maximum = options.maximumBytes ?? SEGMENTED_DOWNLOAD_CONTRACT.maximumTotalBytes;
    if (!Number.isSafeInteger(maximum) || maximum < 0 || maximum > SEGMENTED_DOWNLOAD_CONTRACT.maximumTotalBytes) throw new Error("segmented-download-cap-invalid");
    if (encoding !== "identity" && encoding !== "base64") throw new Error("segmented-download-marker-invalid");
    const limit = options.pendingLimit ?? 8;
    if (!Number.isSafeInteger(limit) || limit < 1) throw new Error("typed-download-pending-limit-invalid");
    const initial = segmentedAbortReason(options.signal); if (initial !== undefined) throw initial;
    sink = await (options.sinkFactory ?? createSegmentedDownloadSink)(filename, mimeType);
    while (true) {
      const before = segmentedAbortReason(options.signal); if (before !== undefined) throw before;
      const result = await port.read(captured);
      if (result.tag === "complete") { eof = true; retirement.retainDrive(captured, port); await retirement.retry(); break; }
      const after = segmentedAbortReason(options.signal); if (after !== undefined) throw after;
      if (result.tag === "pending") { if (++pending >= limit) throw new Error("typed-download-read-pending"); continue; }
      if (result.tag === "unknown") throw new Error("typed-download-read-unknown");
      if (result.tag !== "chunk") throw new Error("typed-download-read-invalid");
      pending = 0;
      const chunk = admitSegmentedDownloadChunk(result.val);
      if (chunk === undefined) throw new Error(SEGMENTED_DOWNLOAD_REFUSAL.chunkType);
      if (++taken > SEGMENTED_DOWNLOAD_CONTRACT.maximumOutstandingChunks) throw new Error(SEGMENTED_DOWNLOAD_REFUSAL.outstandingOverCap);
      sourceBytes += chunk.byteLength;
      if (sourceBytes > maximum) throw new Error(SEGMENTED_DOWNLOAD_REFUSAL.totalOverCap);
      if (encoding === "identity") await sink.write(chunk);
      else {
        const available = tail + asciiChunk(chunk), complete = Math.max(0, available.length - (available.length % 4) - 4);
        if (complete > 0) await sink.write(decodeBase64Block(available.slice(0, complete), false));
        tail = available.slice(complete);
      }
    }
    const aborted = segmentedAbortReason(options.signal); if (aborted !== undefined) throw aborted;
    if (encoding === "base64" && tail.length > 0) await sink.write(decodeBase64Block(tail, true));
    await sink.close();
  } catch (error) {
    if (!eof) { retirement.retain(captured, port); await retirement.retry(); }
    if (sink) { try { await sink.abort(error); } catch {} }
    throw error;
  }
}

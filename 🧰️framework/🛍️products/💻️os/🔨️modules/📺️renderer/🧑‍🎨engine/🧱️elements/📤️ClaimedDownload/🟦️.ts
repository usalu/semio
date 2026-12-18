/** 📥️ Delivers bounded claimed geometry through source-bound reads and paid page acknowledgements. */
import type { SegmentedDownloadSinkFactory } from "../📤️SegmentedDownload/🟦️.ts";

export { CLAIMED_DOWNLOAD_HANDLE, CLAIMED_DOWNLOAD_MARKER_PREFIX } from "@semio-tech/framework/actor/wire-turn";
const MAXIMUM_GEOMETRY_BYTES = 65536;
const MAXIMUM_PAGE_BYTES = 4096;
const MAXIMUM_PENDING_TURNS = 1024;
const U64_MAXIMUM = (1n << 64n) - 1n;

export type ClaimedDownloadSource = Readonly<{ operation: bigint; generation: bigint }>;
export type ClaimedDownloadAction = "read" | "acknowledge" | "close" | "cancel";
export type ClaimedDownloadChunk = Readonly<{ offset: bigint; bytes?: Uint8Array; outputClosed: boolean }>;
export type ClaimedDownloadReply = Readonly<{
  chunk?: ClaimedDownloadChunk;
  acknowledged: boolean;
  sourceClosed: boolean;
}>;
export type MountedDownloadStep = (instanceId: number, operationId: bigint, generation: bigint, offset: bigint, length: number, action: ClaimedDownloadAction) => Promise<ClaimedDownloadReply>;
/** 🔐️ Each transport call must settle its complete original-turn receipt and bind the mounted handle. */
export type ClaimedDownloadTransport = Readonly<{
  step: (action: ClaimedDownloadAction, offset: bigint, length: number) => Promise<ClaimedDownloadReply & { receipt: ClaimedDownloadSource }>;
}>;

/** 🪪️ Reads the mounted operation and its exact cap from the admitted download effect. */
export function claimedDownloadHandle(data: string, encoding: string): { source: ClaimedDownloadSource; maximumBytes: number } {
  const match = /^semio-claimed-handle-v1:(0|[1-9][0-9]{0,19}):([1-9][0-9]{0,4})$/u.exec(encoding);
  if (!match || !/^[1-9][0-9]{0,19}$/u.test(data)) throw new Error("claimed-download-invalid-admission");
  const source = { operation: BigInt(data), generation: BigInt(match[1]!) };
  const maximumBytes = Number(match[2]);
  if (source.operation > U64_MAXIMUM || source.generation > U64_MAXIMUM || maximumBytes > MAXIMUM_GEOMETRY_BYTES) {
    throw new Error("claimed-download-invalid-admission");
  }
  return { source, maximumBytes };
}

const check = (signal?: AbortSignal): void => { if (signal?.aborted) throw signal.reason ?? new Error("claimed-download-cancelled"); };

/** 🌊️ Writes and acknowledges each page before requesting the next, then closes the paid source before exposing the file. */
export async function drainClaimedDownload(input: Readonly<{ source: ClaimedDownloadSource; filename: string; mimeType: string; maximumBytes: number; transport: ClaimedDownloadTransport; sinkFactory: SegmentedDownloadSinkFactory; signal?: AbortSignal }>): Promise<void> {
  const { source, transport, signal, maximumBytes } = input;
  if (source.operation <= 0n || source.operation > U64_MAXIMUM || source.generation < 0n || source.generation > U64_MAXIMUM || !Number.isSafeInteger(maximumBytes) || maximumBytes <= 0 || maximumBytes > MAXIMUM_GEOMETRY_BYTES) {
    throw new Error("claimed-download-invalid-admission");
  }
  let sourceClosed = false;
  let offset = 0n;
  let sink: Awaited<ReturnType<SegmentedDownloadSinkFactory>> | undefined;
  async function turn(action: ClaimedDownloadAction, length: number, ready: (reply: ClaimedDownloadReply) => boolean): Promise<ClaimedDownloadReply> {
    for (let pending = 0; pending < MAXIMUM_PENDING_TURNS; pending++) {
      if (action !== "cancel") check(signal);
      const reply = await transport.step(action, offset, length);
      if (reply.receipt.operation !== source.operation || reply.receipt.generation !== source.generation) {
        throw new Error("claimed-download-source-mismatch");
      }
      if (ready(reply)) return reply;
    }
    throw new Error("claimed-download-turn-stalled");
  }
  try {
    check(signal);
    sink = await input.sinkFactory(input.filename, input.mimeType);
    for (;;) {
      const { chunk } = await turn("read", 0, reply => reply.chunk !== undefined);
      check(signal);
      if (!chunk || chunk.offset !== offset) throw new Error("claimed-download-source-mismatch");
      const bytes = chunk.bytes;
      if (bytes !== undefined) {
        if (!(bytes instanceof Uint8Array) || bytes.byteLength === 0 || bytes.byteLength > MAXIMUM_PAGE_BYTES || offset + BigInt(bytes.byteLength) > BigInt(maximumBytes)) {
          throw new Error("claimed-download-bound");
        }
        await sink.write(bytes);
        await turn("acknowledge", bytes.byteLength, reply => reply.acknowledged);
        offset += BigInt(bytes.byteLength);
      } else if (!chunk.outputClosed) {
        throw new Error("claimed-download-empty-page");
      }
      if (chunk.outputClosed) break;
    }
    if (offset === 0n) throw new Error("claimed-download-empty-output");
    await turn("close", 0, reply => reply.sourceClosed);
    sourceClosed = true;
    check(signal);
    await sink.close();
  } catch (error) {
    if (sink) await sink.abort(error).catch(() => {});
    if (!sourceClosed) await turn("cancel", 0, reply => reply.sourceClosed).catch(() => {});
    throw error;
  }
}

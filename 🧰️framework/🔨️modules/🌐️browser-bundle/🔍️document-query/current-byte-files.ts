import { BYTE_FILE_URL_SCHEME, parseByteFileUrl, createByteFileRangeReaderV1, type ByteReference } from "../../📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";

const counter = /^(0|[1-9][0-9]{0,19})$/;
const revisionHash = /^[a-f0-9]{64}$/;
const maximumCounter = (1n << 64n) - 1n;

type CurrentReceipt = Readonly<{
  generation: string;
  incarnation: string;
  revision: string;
  roots: ReadonlyMap<string, ByteReference>;
}>;
type CurrentRead = Readonly<{ signal: AbortSignal; active: () => boolean }>;
export const CURRENT_BYTE_REFERENCE_CAPABILITY = "current-byte-reference-v1";
const identityRequest = "identity";
export type CurrentByteReferenceQuery = (payload: string, signal: AbortSignal) => Promise<string | undefined>;

function validCounter(value: unknown): value is string {
  return typeof value === "string" && counter.test(value) && BigInt(value) <= maximumCounter;
}

/** 🪪 Decodes the snapshot-only receipt of the captured actor. */
export function decodeCurrentByteReferencesV1(value: unknown): CurrentReceipt {
  const invalid = () => new Error("current-byte-references.invalid-receipt");
  if (value === null || typeof value !== "object" || Object.keys(value).length !== 5) throw invalid();
  const { version, generation, incarnation, revision, references } = value as Record<string, unknown>;
  if (version !== 1 || !validCounter(generation) || !validCounter(incarnation) ||
      typeof revision !== "string" || !revisionHash.test(revision) || !Array.isArray(references) || references.length > 1024) throw invalid();
  const roots = new Map<string, ByteReference>();
  let previous: string | undefined;
  for (const reference of references) {
    if (typeof reference !== "string") throw invalid();
    const url = BYTE_FILE_URL_SCHEME + reference;
    const file = parseByteFileUrl(url);
    if (file === null || (previous !== undefined && file.root <= previous)) throw invalid();
    roots.set(url, file);
    previous = file.root;
  }
  return { generation, incarnation, revision, roots };
}

/** 🗂️ Reads authored byte files for one still-active actor operation using its exact current snapshot receipt. */
export async function beginCurrentByteFileReadV1(
  query: CurrentByteReferenceQuery,
  load: (hash: string, signal: AbortSignal) => Promise<Uint8Array | undefined>,
  control: CurrentRead,
  expectedRevision: string,
) {
  const assertActive = () => {
    control.signal.throwIfAborted();
    if (!control.active()) throw new Error("current-byte-references.retired");
  };
  const waitForRead = <T>(start: () => Promise<T>): Promise<T> => {
    assertActive();
    const { signal } = control;
    const cancellation = Promise.withResolvers<never>();
    const onAbort = () => cancellation.reject(signal.reason);
    signal.addEventListener("abort", onAbort, { once: true });
    const read = Promise.resolve().then(() => {
      assertActive();
      return start();
    });
    return Promise.race([read, cancellation.promise]).finally(() => signal.removeEventListener("abort", onAbort));
  };
  const capture = async (url: string) => {
    const value = await waitForRead(() => query(url, control.signal));
    assertActive();
    if (value === undefined || value.length > 2048) throw new Error("current-byte-references.unowned");
    const result = decodeCurrentByteReferencesV1(JSON.parse(value));
    if (url === identityRequest ? result.roots.size !== 0 : result.roots.size !== 1 || !result.roots.has(url)) {
      throw new Error("current-byte-references.invalid-receipt");
    }
    return result;
  };
  const held = await capture(identityRequest);
  if (held.revision !== expectedRevision) throw new Error("current-byte-references.changed");
  const assertCurrent = async (url: string) => {
    const current = await capture(url);
    if (held.revision !== current.revision || held.generation !== current.generation || held.incarnation !== current.incarnation) {
      throw new Error("current-byte-references.changed");
    }
  };
  const readRange = createByteFileRangeReaderV1(async hash => {
    assertActive();
    const result = await load(hash, control.signal);
    assertActive();
    return result;
  });
  const readCurrent = async (url: string, from: number, end: number | undefined, maximumBytes: number, progress?: (received: number, total: number) => void): Promise<Uint8Array> => {
    assertActive();
    const file = parseByteFileUrl(url);
    if (!file) throw new Error("current-byte-references.unowned");
    const to = end ?? file.byteSize;
    if (!Number.isSafeInteger(maximumBytes) || !Number.isSafeInteger(from) || !Number.isSafeInteger(to) ||
        from < 0 || from > to || to > file.byteSize || to - from > maximumBytes) {
      throw new Error("current-byte-references.extent");
    }
    await assertCurrent(url);
    const bytes = await waitForRead(() => readRange(file, from, to, { signal: control.signal, progress }));
    await assertCurrent(url);
    return bytes;
  };
  return {
    read: (url: string, maximumBytes: number, progress?: (received: number, total: number) => void) => readCurrent(url, 0, undefined, maximumBytes, progress),
    readRange: (url: string, from: number, to: number, maximumBytes: number, progress?: (received: number, total: number) => void) => readCurrent(url, from, to, maximumBytes, progress),
    assertCurrent: (url = identityRequest) => assertCurrent(url),
  };
}

import catalogPolicy from "../../../../../../../../../../🔨️modules/🗜️deflate/🎒️zip/📚️bundle/🎒️catalog/🔣️.json";
import { createGlbStreamFraming } from "../../../../../../../../../../🔨️modules/🧊️3d/🗿️model/glb-framing.ts";
import { BYTE_CHUNK_BYTES, parseByteFileUrl } from "../../../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { StoredZipStream } from "../../../../../../../../../../🔨️modules/🗜️deflate/🎒️zip/🧵️stream/🟦️.ts";
import { BundleBudget } from "../../../../../../../../../../🔨️modules/🗜️deflate/🎒️zip/📚️bundle/🟦️.ts";
import { drainSegmentedMediaExport, SEGMENTED_DOWNLOAD_MARKER_PREFIX, type SegmentedDownloadSinkFactory } from "../../../../📤️SegmentedDownload/🟦️.ts";

export const RETAINED_ZIP_ENCODING = "retained-zip-v1";
export const RETAINED_ZIP_PLAN_MEDIA_TYPE = "application/vnd.semio.retained-zip-plan+json";
export const RETAINED_ZIP_MAXIMUM_BYTES = catalogPolicy.const.streamedArchiveBytes;
const maximumInlinePlanBytes = 256 * 1024;
const maximumPagedPlanBytes = 5 * 1024 * 1024;
const maximumInlineMemberBytes = 750_000;
const utf8 = new TextEncoder();
const loneSurrogate = /[\uD800-\uDFFF]/u;
const invalidFilename = /[/\\\u0000-\u001f\u007f-\u009f:]/;
const invalidArchivePath = /[^A-Za-z0-9._/-]/;

/** 📏 The requested retained archive exceeds the admitted ZIP extent before delivery. */
export class RetainedZipArchiveSizeRefusal extends Error {
  readonly maximumBytes = RETAINED_ZIP_MAXIMUM_BYTES;
  constructor() { super("retained-zip.extent"); }
}

type PlannedEntry = { path: string; size: number } & ({ bytes: Uint8Array } | { reference: string });
type BoundRead = Readonly<{
  readRange: (reference: string, from: number, to: number, maximumBytes: number) => Promise<Uint8Array>;
  assertCurrent: () => Promise<void>;
}>;
type Delivery = Readonly<{
  signal: AbortSignal;
  active: () => boolean;
  beginRead: (revision: string) => Promise<BoundRead>;
  sinkFactory: SegmentedDownloadSinkFactory;
  progress?: (completed: number, total: number) => void;
}>;

function inlineBytes(value: string) {
  if (value.length > Math.ceil(maximumInlineMemberBytes / 3) * 4) throw new Error("retained-zip.extent");
  const decoded = atob(value);
  if (btoa(decoded) !== value) throw new Error("retained-zip.invalid-base64");
  return Uint8Array.from(decoded, char => char.charCodeAt(0));
}

/** 📋️ Admits all entries, including the final ZIP framing, before reading or writing any attachment. */
export function decodeRetainedZipPlan(data: string) {
  if (data.length > maximumInlinePlanBytes || utf8.encode(data).length > maximumInlinePlanBytes) throw Error("retained-zip.invalid-plan");
  return decodePlan(data);
}

function decodePlan(data: string): { revision: string; entries: PlannedEntry[]; archiveBytes: number } {
  const invalid = () => new Error("retained-zip.invalid-plan");
  const plan: unknown = JSON.parse(data);
  if (plan === null || typeof plan !== "object" || Object.keys(plan).length !== 3 ||
      !("version" in plan) || plan.version !== 1 || !("revision" in plan) || typeof plan.revision !== "string" ||
      plan.revision.length !== 64 || !/^[0-9a-f]{64}$/.test(plan.revision) || !("entries" in plan) || !Array.isArray(plan.entries) ||
      plan.entries.length < 1 || plan.entries.length > catalogPolicy.const.meshCount + 1) throw invalid();
  const paths = new Set<string>();
  const budget = new BundleBudget();
  const entries = plan.entries.map((entry: unknown): PlannedEntry => {
    if (entry === null || typeof entry !== "object" || Object.keys(entry).length !== 2 ||
        !("path" in entry) || typeof entry.path !== "string" || entry.path.length > 256 || invalidArchivePath.test(entry.path) ||
        entry.path.split("/").some(part => part === "" || part === "." || part === ".." || part.endsWith(".") ||
          /^(con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\.|$)/i.test(part))) throw invalid();
    const path = entry.path;
    const folded = path.toLowerCase();
    if ([...paths].some(prior => prior === folded || prior.startsWith(folded + "/") || folded.startsWith(prior + "/"))) throw invalid();
    paths.add(folded);
    let planned: PlannedEntry;
    if ("reference" in entry && typeof entry.reference === "string") {
      const file = parseByteFileUrl(entry.reference);
      if (file === null) throw invalid();
      if (file.byteSize > catalogPolicy.const.meshBytes) throw Error("retained-zip.member-size");
      planned = { path, size: file.byteSize, reference: entry.reference };
    } else {
      const bytes = "text" in entry && typeof entry.text === "string" && !loneSurrogate.test(entry.text) ? utf8.encode(entry.text)
        : "base64" in entry && typeof entry.base64 === "string" ? inlineBytes(entry.base64) : null;
      if (bytes === null) throw invalid();
      planned = { path, size: bytes.byteLength, bytes };
    }
    if ("bytes" in planned && planned.size > maximumInlineMemberBytes) throw new Error("retained-zip.extent");
    if (budget.admit(path.length, planned.size, RETAINED_ZIP_MAXIMUM_BYTES) !== null) throw new RetainedZipArchiveSizeRefusal();
    return planned;
  });
  return { revision: plan.revision, entries, archiveBytes: budget.archiveBytes() };
}

/** 🧳️ Writes ZIP records in order and publishes only while the original actor still owns the snapshot. */
export async function deliverRetainedZipPlan(filename: string, mimeType: string, data: string, delivery: Delivery): Promise<number> {
  assertZipDownload(filename, mimeType, delivery);
  return deliverZip(filename, decodeRetainedZipPlan(data), delivery);
}

/** 📃️ Drains the bounded plan handle before opening the user's ZIP destination. */
export async function deliverSegmentedRetainedZipPlan(
  filename: string, operation: string, marker: string | undefined, takeChunk: (operation: bigint) => Promise<Uint8Array | undefined>, delivery: Delivery,
): Promise<number> {
  assertZipDownload(filename, "application/zip", delivery);
  if (marker !== SEGMENTED_DOWNLOAD_MARKER_PREFIX + "identity") throw Error("retained-zip.invalid-plan");
  const { signal, active } = delivery;
  const decoder = new TextDecoder("utf-8", { fatal: true });
  const parts: string[] = [];
  await drainSegmentedMediaExport(filename, RETAINED_ZIP_PLAN_MEDIA_TYPE, operation, marker, id => {
    signal.throwIfAborted();
    if (!active()) throw Error("retained-zip.owner-retired");
    return takeChunk(id);
  }, {
    signal, maximumBytes: maximumPagedPlanBytes,
    sinkFactory: async () => ({
      write: async chunk => { parts.push(decoder.decode(chunk, { stream: true })); },
      close: async () => { parts.push(decoder.decode()); },
      abort: async () => { parts.length = 0; },
    }),
  });
  const data = parts.join("");
  parts.length = 0;
  assertZipActive(delivery);
  return deliverZip(filename, decodePlan(data), delivery);
}

function assertZipActive({ signal, active }: Delivery): void {
  signal.throwIfAborted();
  if (!active()) throw Error("retained-zip.owner-retired");
}

function assertZipDownload(filename: string, mimeType: string, delivery: Delivery): void {
  assertZipActive(delivery);
  if (mimeType !== "application/zip" || utf8.encode(filename).length > 255 || filename.length <= 4 ||
      loneSurrogate.test(filename) || !filename.toLowerCase().endsWith(".zip") || invalidFilename.test(filename)) {
    throw Error("retained-zip.invalid-download");
  }
}

async function deliverZip(filename: string, plan: ReturnType<typeof decodePlan>, delivery: Delivery): Promise<number> {
  const { beginRead, sinkFactory } = delivery;
  const assertActive = () => assertZipActive(delivery);
  const { revision, entries, archiveBytes: total } = plan;
  const read = await beginRead(revision);
  assertActive();
  const sink = await sinkFactory(filename, "application/zip");
  const zip = new StoredZipStream();
  let written = 0;
  const write = async (part: Uint8Array) => {
    assertActive();
    if (part.length > total - written) throw new Error("retained-zip.extent");
    await sink.write(part);
    assertActive();
    written += part.length;
    delivery.progress?.(Math.min(written, total - 1), total);
  };
  try {
    assertActive();
    delivery.progress?.(0, total);
    for (const entry of entries) {
      const frame = entry.path.toLowerCase().endsWith(".glb") ? createGlbStreamFraming(entry.size) : undefined;
      const range = "reference" in entry
        ? async (from: number, to: number) => {
            assertActive();
            const bytes = await read.readRange(entry.reference, from, to, BYTE_CHUNK_BYTES);
            assertActive();
            if (bytes.length !== to - from) throw new Error("retained-zip.member-size");
            return bytes;
          }
        : async (from: number, to: number) => entry.bytes.subarray(from, to);
      await write(zip.beginEntry(entry.path));
      for (let from = 0; from < entry.size; from += BYTE_CHUNK_BYTES) {
        const bytes = await range(from, Math.min(from + BYTE_CHUNK_BYTES, entry.size));
        frame?.append(bytes);
        for (let at = 0; at < bytes.length; at += StoredZipStream.maximumChunkBytes) {
          await write(zip.writeChunk(bytes.subarray(at, at + StoredZipStream.maximumChunkBytes)));
        }
      }
      if (frame && !frame.valid()) throw new Error("retained-zip.invalid-glb");
      await write(zip.endEntry());
    }
    for (let part = zip.finishOne(); part !== null; part = zip.finishOne()) await write(part);
    if (written !== total) throw new Error("retained-zip.extent");
    await read.assertCurrent();
    assertActive();
    await sink.close();
    delivery.progress?.(written, total);
    return written;
  } catch (error) {
    await sink.abort(error).catch(() => undefined);
    throw error;
  }
}
